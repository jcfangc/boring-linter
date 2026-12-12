use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use boring_linter::{Diagnostic, Severity};
use clap::Args;
use serde::Deserialize;

use crate::{Format, render, validate_file};

#[derive(Args)]
pub(crate) struct WorkflowArgs {
    /// GitHub Actions workflow file.
    workflow: PathBuf,
    /// Job ID of the publishing job.
    #[arg(long)]
    release_job: String,
    /// Job ID that must precede publication. Repeat for each required job.
    #[arg(long, required = true)]
    requires: Vec<String>,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

#[derive(Deserialize)]
struct Workflow {
    jobs: BTreeMap<String, Job>,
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
}

pub(crate) fn run_workflow(args: WorkflowArgs) -> io::Result<bool> {
    validate_file(&args.workflow)?;
    let source = fs::read_to_string(&args.workflow)?;
    let workflow: Workflow = serde_yaml_ng::from_str(&source)
        .map_err(|error| io::Error::other(format!("{}: {error}", args.workflow.display())))?;
    workflow.validate_dependencies()?;
    let predecessors = workflow.predecessors(&args.release_job);
    let required: BTreeSet<_> = args.requires.iter().collect();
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
    if let Some(release) = workflow.jobs.get(&args.release_job)
        && release
            .condition
            .as_deref()
            .is_some_and(has_failure_status_call)
    {
        findings.push(failure_review(
            &args.workflow,
            format!(
                "Release job {:?} uses a status function that overrides the implicit success check.",
                args.release_job
            ),
        ));
    }
    render(io::stdout().lock(), args.format, &findings)?;
    Ok(!findings.is_empty())
}

impl Job {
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
