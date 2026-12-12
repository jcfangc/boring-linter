use std::collections::BTreeSet;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use boring_linter::git_worktree::ReviewSnapshot;
use boring_linter::{Diagnostic, Severity};
use clap::Args;
use serde::Deserialize;

use crate::{Format, render, validate_file};

#[derive(Args)]
pub(crate) struct ReviewRecordArgs {
    /// JSON record for one reviewed work unit.
    record: PathBuf,
    /// Match the final review to this commit instead of the current index.
    #[arg(long)]
    commit: Option<String>,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    intent_and_scope: String,
    completion: String,
    evidence: Vec<String>,
    review: Vec<Round>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Round {
    reviewer: String,
    model: String,
    reasoning_effort: String,
    snapshot: ReviewSnapshot,
    verdict: Verdict,
    #[serde(default)]
    findings: Vec<Finding>,
    #[serde(default)]
    resolutions: Vec<Resolution>,
}

#[derive(Deserialize, Eq, PartialEq)]
#[serde(rename_all = "UPPERCASE")]
enum Verdict {
    Pass,
    Block,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Finding {
    id: String,
    detail: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Resolution {
    id: String,
    fix: String,
    rationale: String,
    regression: Regression,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Regression {
    Automated { before: String, after: String },
    Manual { reason: String },
}

fn require_text(field: &str, value: &str) -> io::Result<()> {
    if value.trim().is_empty() {
        return Err(io::Error::other(format!(
            "Review record field {field} is empty."
        )));
    }
    Ok(())
}

impl Record {
    fn validate(&self) -> io::Result<&Round> {
        require_text("intent_and_scope", &self.intent_and_scope)?;
        require_text("completion", &self.completion)?;
        if self.evidence.is_empty() {
            return Err(io::Error::other("A review record requires evidence."));
        }
        for reference in &self.evidence {
            require_text("evidence", reference)?;
        }
        let final_round = self.review.last().ok_or_else(|| {
            io::Error::other("A review record requires at least one review round.")
        })?;
        let mut outstanding = BTreeSet::new();
        let mut seen = BTreeSet::new();
        for round in &self.review {
            require_text("reviewer", &round.reviewer)?;
            require_text("model", &round.model)?;
            require_text("reasoning_effort", &round.reasoning_effort)?;
            round.snapshot.validate()?;

            // Every BLOCK finding carries its own fix and regression evidence into re-review.
            for resolution in &round.resolutions {
                if !outstanding.remove(resolution.id.as_str()) {
                    return Err(io::Error::other(format!(
                        "Resolution {:?} does not match a pending finding.",
                        resolution.id
                    )));
                }
                require_text("resolution.fix", &resolution.fix)?;
                require_text("resolution.rationale", &resolution.rationale)?;
                match &resolution.regression {
                    Regression::Automated { before, after } => {
                        require_text("regression.before", before)?;
                        require_text("regression.after", after)?;
                    }
                    Regression::Manual { reason } => require_text("regression.reason", reason)?,
                }
            }
            if !outstanding.is_empty() {
                return Err(io::Error::other(format!(
                    "Re-review requires a resolution for every prior BLOCK finding: {outstanding:?}."
                )));
            }
            if (round.verdict == Verdict::Pass) != round.findings.is_empty() {
                return Err(io::Error::other(
                    "A BLOCK round requires findings and a PASS round has no blocking findings.",
                ));
            }
            for finding in &round.findings {
                require_text("finding.id", &finding.id)?;
                require_text("finding.detail", &finding.detail)?;
                if !seen.insert(finding.id.as_str()) {
                    return Err(io::Error::other(format!(
                        "Duplicate finding ID {:?}.",
                        finding.id
                    )));
                }
                outstanding.insert(finding.id.as_str());
            }
        }
        Ok(final_round)
    }
}

pub(crate) fn run_review_record(args: ReviewRecordArgs) -> io::Result<bool> {
    validate_file(&args.record)?;
    let record: Record = serde_json::from_reader(io::BufReader::new(File::open(&args.record)?))?;
    let final_round = record.validate()?;
    let actual = match args.commit.as_deref() {
        Some(commit) => ReviewSnapshot::read_commit(commit)?,
        None => ReviewSnapshot::read_index()?,
    };

    let mut findings = Vec::new();
    if final_round.verdict == Verdict::Block {
        for finding in &final_round.findings {
            findings.push(diagnostic(
                &args.record,
                "REVIEW_BLOCKED",
                format!("{}: {}", finding.id, finding.detail),
                "Record the fix, rationale and regression outcome, then request re-review.",
            ));
        }
    }
    if actual != final_round.snapshot {
        findings.push(diagnostic(
            &args.record,
            "REVIEW_SNAPSHOT",
            "The current Git snapshot differs from the final review round.".into(),
            "Review the actual staged change and associate its snapshot with the review.",
        ));
    }
    render(io::stdout().lock(), args.format, &findings)?;
    Ok(!findings.is_empty())
}

fn diagnostic<'a>(
    path: &'a Path,
    rule: &'static str,
    cause: String,
    remedy: &'static str,
) -> Diagnostic<'a> {
    Diagnostic {
        rule,
        path,
        line: 1,
        severity: Severity::Error,
        cause,
        remedy,
        exemption_reason: None,
    }
}
