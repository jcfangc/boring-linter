use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};

use boring_linter::{Diagnostic, Severity};
use clap::Args;
use serde::Deserialize;

use crate::{Format, render, validate_file};

#[derive(Args)]
pub(crate) struct GitHubRunArgs {
    /// GitHub Actions jobs response, or an array of complete paginated responses.
    jobs: PathBuf,
    /// Expected workflow run ID.
    #[arg(long)]
    run_id: NonZeroU64,
    /// Require every job to report this attempt number.
    #[arg(long)]
    run_attempt: Option<NonZeroU64>,
    /// Expected commit SHA from the selected run.
    #[arg(long)]
    head_sha: String,
    /// Exact job name expected to succeed. Repeat to require more jobs.
    #[arg(
        long,
        required_unless_present = "requires_step",
        allow_hyphen_values = true
    )]
    requires: Vec<String>,
    /// Exact job and step names expected to succeed.
    #[arg(long, num_args = 2, value_names = ["JOB", "STEP"], allow_hyphen_values = true)]
    requires_step: Vec<String>,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Responses {
    One(Page),
    Many(Vec<Page>),
}

#[derive(Deserialize)]
struct Page {
    total_count: usize,
    jobs: Vec<Job>,
}

#[derive(Deserialize)]
struct Job {
    id: NonZeroU64,
    run_id: NonZeroU64,
    run_attempt: Option<NonZeroU64>,
    head_sha: String,
    name: String,
    #[serde(flatten)]
    result: ResultStatus,
    #[serde(default)]
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    name: String,
    #[serde(flatten)]
    result: ResultStatus,
}

#[derive(Deserialize)]
struct ResultStatus {
    status: String,
    conclusion: Option<String>,
}

impl ResultStatus {
    fn succeeded(&self) -> bool {
        self.status == "completed" && self.conclusion.as_deref() == Some("success")
    }
}

impl Responses {
    fn checked_jobs(
        self,
        run_id: NonZeroU64,
        head_sha: &str,
        run_attempt: Option<NonZeroU64>,
    ) -> io::Result<Vec<Job>> {
        let pages = match self {
            Self::One(page) => vec![page],
            Self::Many(pages) => pages,
        };
        let total = pages
            .first()
            .ok_or_else(|| io::Error::other("The jobs response contains no pages."))?
            .total_count;
        if pages.iter().any(|page| page.total_count != total) {
            return Err(io::Error::other("The jobs pages disagree on total_count."));
        }
        let jobs: Vec<_> = pages.into_iter().flat_map(|page| page.jobs).collect();
        if jobs.len() != total {
            return Err(io::Error::other(format!(
                "Expected {total} jobs, received {}. Collect every page for the selected run attempt.",
                jobs.len()
            )));
        }
        let attempt = run_attempt.or_else(|| jobs.first().and_then(|job| job.run_attempt));
        let mut ids = BTreeSet::new();
        for job in &jobs {
            if !ids.insert(job.id) {
                return Err(io::Error::other(format!("Duplicate job ID {}.", job.id)));
            }
            if job.run_id != run_id || !job.head_sha.eq_ignore_ascii_case(head_sha) {
                return Err(io::Error::other(format!(
                    "Job {} does not match the expected workflow run ID and head SHA.",
                    job.id
                )));
            }
            if job.run_attempt != attempt {
                return Err(io::Error::other(format!(
                    "Job {} does not report the same workflow run attempt as the selected evidence.",
                    job.id
                )));
            }
        }
        Ok(jobs)
    }
}

pub(crate) fn run_github_run(args: GitHubRunArgs) -> io::Result<bool> {
    if !matches!(args.head_sha.len(), 40 | 64)
        || !args.head_sha.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(io::Error::other("Expected a full hexadecimal --head-sha."));
    }
    validate_file(&args.jobs)?;
    let responses: Responses =
        serde_json::from_reader(io::BufReader::new(File::open(&args.jobs)?))?;
    let jobs = responses.checked_jobs(args.run_id, &args.head_sha, args.run_attempt)?;

    let mut expected: BTreeMap<&str, BTreeSet<&str>> = args
        .requires
        .iter()
        .map(|name| (name.as_str(), BTreeSet::new()))
        .collect();
    for [job, step] in args.requires_step.as_chunks::<2>().0 {
        expected.entry(job).or_default().insert(step);
    }

    let mut jobs_by_name: BTreeMap<&str, Vec<&Job>> = BTreeMap::new();
    for job in &jobs {
        jobs_by_name.entry(&job.name).or_default().push(job);
    }
    let mut findings = Vec::new();
    for (name, steps) in expected {
        let Some([job]) = jobs_by_name.get(name).map(Vec::as_slice) else {
            findings.push(finding(
                &args.jobs,
                format!("Expected exactly one required job named {name:?}."),
            ));
            continue;
        };
        if !job.result.succeeded() {
            findings.push(finding(
                &args.jobs,
                format!(
                    "Required job {name:?} reports status {:?} and conclusion {:?}.",
                    job.result.status, job.result.conclusion
                ),
            ));
        }
        for name_step in steps {
            let mut matching = job.steps.iter().filter(|step| step.name == name_step);
            let cause = match (matching.next(), matching.next()) {
                (Some(step), None) if step.result.succeeded() => continue,
                (Some(step), None) => format!(
                    "Required step {name_step:?} in job {name:?} reports status {:?} and conclusion {:?}.",
                    step.result.status, step.result.conclusion
                ),
                _ => format!(
                    "Expected exactly one required step named {name_step:?} in job {name:?}."
                ),
            };
            findings.push(finding(&args.jobs, cause));
        }
    }
    render(io::stdout().lock(), args.format, &findings)?;
    Ok(!findings.is_empty())
}

fn finding(path: &Path, cause: String) -> Diagnostic<'_> {
    Diagnostic {
        rule: "GITHUB_RUN_RESULT",
        path,
        line: 1,
        severity: Severity::Error,
        cause,
        remedy: "Inspect the selected workflow run attempt and require all intended validation jobs and steps to conclude successfully.",
        exemption_reason: None,
    }
}
