use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use boring_linter::{Diagnostic, Severity};
use clap::Args;
use serde::de::{self, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::{Format, render, validate_file};

#[derive(Args)]
pub(crate) struct WorkflowArgs {
    /// GitHub Actions workflow file.
    workflow: PathBuf,
    /// Job ID of the publishing job.
    #[arg(long)]
    release_job: String,
    /// Job ID that must precede publication. Repeat for each required job.
    #[arg(long, required_unless_present = "requires_step")]
    requires: Vec<String>,
    /// Required verification step, written JOB:STEP using workflow IDs.
    #[arg(long)]
    requires_step: Vec<RequiredStep>,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

#[derive(Clone, Eq, Ord, PartialEq, PartialOrd)]
struct RequiredStep {
    job: String,
    step: String,
}

impl FromStr for RequiredStep {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let (job, step) = value
            .split_once(':')
            .filter(|(job, step)| !job.is_empty() && !step.is_empty() && !step.contains(':'))
            .ok_or("use JOB:STEP with the workflow job and step IDs")?;
        Ok(Self {
            job: job.to_ascii_lowercase(),
            step: step.to_ascii_lowercase(),
        })
    }
}

#[derive(Deserialize)]
struct Workflow {
    #[serde(deserialize_with = "deserialize_jobs")]
    jobs: BTreeMap<String, Job>,
}

fn deserialize_jobs<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, Job>, D::Error> {
    struct Jobs;

    impl<'de> Visitor<'de> for Jobs {
        type Value = BTreeMap<String, Job>;

        fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str("workflow jobs keyed by unique job ID")
        }

        fn visit_map<M: MapAccess<'de>>(self, mut entries: M) -> Result<Self::Value, M::Error> {
            let mut jobs = BTreeMap::new();
            while let Some((name, mut job)) = entries.next_entry::<String, Job>()? {
                let mut seen = BTreeSet::new();
                for dependency in job.needs.jobs_mut() {
                    dependency.make_ascii_lowercase();
                    if !seen.insert(dependency.as_str()) {
                        return Err(de::Error::custom(format!(
                            "Job {name:?} repeats dependency {dependency:?}; job IDs are case insensitive."
                        )));
                    }
                }
                if jobs.insert(name.to_ascii_lowercase(), job).is_some() {
                    return Err(de::Error::custom(format!(
                        "Duplicate job ID {name:?}; job IDs are case insensitive."
                    )));
                }
            }
            Ok(jobs)
        }
    }

    deserializer.deserialize_map(Jobs)
}

#[derive(Deserialize)]
struct Job {
    #[serde(default)]
    needs: Needs,
    #[serde(rename = "if")]
    condition: Option<String>,
    #[serde(rename = "continue-on-error")]
    continue_on_error: Option<serde_yaml_ng::Value>,
    #[serde(default)]
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    id: Option<String>,
    #[serde(rename = "if")]
    condition: Option<String>,
    #[serde(rename = "continue-on-error")]
    continue_on_error: Option<serde_yaml_ng::Value>,
}

#[derive(Default, Deserialize)]
#[serde(untagged)]
enum Needs {
    One(String),
    Many(Vec<String>),
    #[default]
    None,
}

impl Needs {
    fn jobs(&self) -> &[String] {
        match self {
            Self::One(job) => std::slice::from_ref(job),
            Self::Many(jobs) => jobs,
            Self::None => &[],
        }
    }
    fn jobs_mut(&mut self) -> &mut [String] {
        match self {
            Self::One(job) => std::slice::from_mut(job),
            Self::Many(jobs) => jobs,
            Self::None => &mut [],
        }
    }
}

pub(crate) fn run_workflow(mut args: WorkflowArgs) -> io::Result<bool> {
    validate_file(&args.workflow)?;
    let source = fs::read_to_string(&args.workflow)?;
    let workflow: Workflow = serde_yaml_ng::from_str(&source)
        .map_err(|error| io::Error::other(format!("{}: {error}", args.workflow.display())))?;
    workflow.validate_dependencies()?;
    args.release_job.make_ascii_lowercase();
    for job in &mut args.requires {
        job.make_ascii_lowercase();
    }
    let predecessors = workflow.predecessors(&args.release_job);
    let required: BTreeSet<_> = args
        .requires
        .iter()
        .chain(args.requires_step.iter().map(|required| &required.job))
        .collect();
    let mut findings: Vec<_> = if workflow.jobs.contains_key(&args.release_job) {
        required
            .difference(&predecessors)
            .map(|job| Diagnostic {
                rule: "GITHUB_RELEASE_NEEDS",
                path: &args.workflow,
                line: 1,
                severity: Severity::Error,
                cause: format!(
                    "Release job {:?} has no needs path to required job {job:?}.",
                    args.release_job
                ),
                remedy: "Declare the required job and connect it to the release job with needs.",
                exemption_reason: None,
            })
            .collect()
    } else {
        vec![Diagnostic {
            rule: "GITHUB_RELEASE_NEEDS",
            path: &args.workflow,
            line: 1,
            severity: Severity::Error,
            cause: format!("Release job {:?} is absent.", args.release_job),
            remedy: "Select the workflow job ID that publishes the build.",
            exemption_reason: None,
        }]
    };
    for name in required.intersection(&predecessors) {
        workflow.jobs[*name].review_failure_policy(name, &args.workflow, &mut findings);
    }
    for required in args.requires_step.iter().collect::<BTreeSet<_>>() {
        if predecessors.contains(&required.job)
            && let Some(finding) =
                workflow.jobs[&required.job].review_required_step(required, &args.workflow)
        {
            findings.push(finding);
        }
    }
    for job in workflow
        .intermediate_gates(&predecessors, &required)
        .into_iter()
        .chain(std::iter::once(args.release_job.as_str()))
    {
        if workflow
            .jobs
            .get(job)
            .and_then(|entry| entry.condition.as_deref())
            .is_some_and(has_failure_status_call)
        {
            findings.push(failure_review(
                &args.workflow,
                format!("Job {job:?} on the release path uses a status function that overrides the implicit success check."),
            ));
        }
    }
    render(io::stdout().lock(), args.format, &findings)?;
    Ok(!findings.is_empty())
}

impl Job {
    fn review_required_step<'a>(
        &self,
        required: &RequiredStep,
        path: &'a Path,
    ) -> Option<Diagnostic<'a>> {
        let mut matches = self.steps.iter().filter(|step| {
            step.id
                .as_deref()
                .is_some_and(|id| id.eq_ignore_ascii_case(&required.step))
        });
        let (severity, detail, remedy) = match (matches.next(), matches.next()) {
            (None, _) => (
                Severity::Error,
                "is missing",
                "Declare the verification step with an explicit id in the specified job.",
            ),
            (Some(_), Some(_)) => (
                Severity::Error,
                "has a duplicate id",
                "Use that step id only once in the required job.",
            ),
            (Some(step), None) => {
                let condition = step.condition.as_deref()?.trim();
                let mut expression = condition
                    .strip_prefix("${{")
                    .and_then(|inner| inner.strip_suffix("}}"))
                    .unwrap_or(condition)
                    .trim();
                while let Some(group) = expression
                    .strip_prefix('(')
                    .and_then(|inner| inner.strip_suffix(')'))
                {
                    expression = group.trim();
                }
                if expression.eq_ignore_ascii_case("true")
                    || expression.split_once('(').is_some_and(|(name, arguments)| {
                        name.trim_end().eq_ignore_ascii_case("success")
                            && arguments
                                .strip_suffix(')')
                                .is_some_and(|arguments| arguments.trim().is_empty())
                    })
                {
                    return None;
                }
                if expression.eq_ignore_ascii_case("false") {
                    (
                        Severity::Error,
                        "is disabled by if: false",
                        "Enable the required verification step.",
                    )
                } else {
                    (
                        Severity::Review,
                        "has an if condition that can affect whether verification runs",
                        "Verify that the required step runs successfully on every path that publishes a release.",
                    )
                }
            }
        };
        Some(Diagnostic {
            rule: "GITHUB_RELEASE_STEP",
            path,
            line: 1,
            severity,
            cause: format!(
                "Step {:?} in required job {:?} {detail}.",
                required.step, required.job
            ),
            remedy,
            exemption_reason: None,
        })
    }

    fn review_failure_policy<'a>(
        &self,
        name: &str,
        path: &'a Path,
        findings: &mut Vec<Diagnostic<'a>>,
    ) {
        if can_continue_on_error(self.continue_on_error.as_ref()) {
            findings.push(failure_review(
                path,
                format!("Required job {name:?} can allow failures via continue-on-error."),
            ));
        }
        for (index, step) in self.steps.iter().enumerate() {
            if can_continue_on_error(step.continue_on_error.as_ref()) {
                findings.push(failure_review(
                    path,
                    format!(
                        "Step {} in required job {name:?} can allow failures via continue-on-error.",
                        index + 1
                    ),
                ));
            }
        }
    }
}

fn can_continue_on_error(value: Option<&serde_yaml_ng::Value>) -> bool {
    value.is_some_and(|value| value.as_bool() != Some(false))
}

fn has_failure_status_call(condition: &str) -> bool {
    let mut chars = condition.char_indices().peekable();
    let mut in_string = false;
    while let Some((start, token)) = chars.next() {
        if token == '\'' {
            // GitHub escapes embedded apostrophes by doubling them.
            in_string = !in_string;
            continue;
        }
        if in_string || !(token.is_ascii_alphanumeric() || token == '_') {
            continue;
        }
        while chars
            .peek()
            .is_some_and(|&(_, ch)| ch.is_ascii_alphanumeric() || ch == '_')
        {
            chars.next();
        }
        let end = chars.peek().map_or(condition.len(), |&(index, _)| index);
        let identifier = &condition[start..end];
        if ["always", "cancelled", "failure"]
            .iter()
            .any(|function| identifier.eq_ignore_ascii_case(function))
            && condition[end..].trim_start().starts_with('(')
        {
            return true;
        }
    }
    false
}

fn failure_review(path: &Path, cause: String) -> Diagnostic<'_> {
    Diagnostic {
        rule: "GITHUB_RELEASE_FAILURE_POLICY",
        path,
        line: 1,
        severity: Severity::Review,
        cause,
        remedy: "Verify that publication requires all selected validation jobs to complete successfully.",
        exemption_reason: None,
    }
}

impl Workflow {
    fn predecessors(&self, release_job: &str) -> BTreeSet<&String> {
        let mut found = BTreeSet::new();
        let Some(release) = self.jobs.get(release_job) else {
            return found;
        };
        let mut pending: Vec<_> = release.needs.jobs().iter().collect();
        while let Some(name) = pending.pop() {
            if found.insert(name) {
                pending.extend(self.jobs[name].needs.jobs());
            }
        }
        found
    }

    fn intermediate_gates<'a>(
        &'a self,
        predecessors: &BTreeSet<&'a String>,
        required: &BTreeSet<&String>,
    ) -> BTreeSet<&'a str> {
        let mut successors: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for job in predecessors {
            for dependency in self.jobs[*job].needs.jobs() {
                successors.entry(dependency).or_default().push(job);
            }
        }

        let mut pending: Vec<_> = required
            .iter()
            .filter_map(|job| successors.get(job.as_str()))
            .flatten()
            .copied()
            .collect();
        let mut gates = BTreeSet::new();
        while let Some(job) = pending.pop() {
            if gates.insert(job)
                && let Some(next) = successors.get(job)
            {
                pending.extend(next);
            }
        }
        gates
    }

    fn validate_dependencies(&self) -> io::Result<()> {
        let mut remaining = BTreeMap::new();
        let mut dependents: BTreeMap<&String, Vec<&String>> = BTreeMap::new();
        let mut ready = Vec::new();
        for (name, job) in &self.jobs {
            remaining.insert(name, job.needs.jobs().len());
            for dependency in job.needs.jobs() {
                if !self.jobs.contains_key(dependency) {
                    return Err(io::Error::other(format!(
                        "Job {name:?} depends on undeclared job {dependency:?}."
                    )));
                }
                dependents.entry(dependency).or_default().push(name);
            }
            if job.needs.jobs().is_empty() {
                ready.push(name);
            }
        }
        let mut visited = 0;
        while let Some(name) = ready.pop() {
            visited += 1;
            for dependent in dependents.get(name).into_iter().flatten() {
                let count = remaining.get_mut(dependent).expect("all jobs counted");
                *count -= 1;
                if *count == 0 {
                    ready.push(dependent);
                }
            }
        }
        if visited != self.jobs.len() {
            return Err(io::Error::other(
                "Workflow job dependencies contain a cycle.",
            ));
        }
        Ok(())
    }
}
