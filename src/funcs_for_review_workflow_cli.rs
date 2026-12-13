use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Write};
use std::path::Path;

use boring_linter::git_worktree::Worktree;
use boring_linter::{Diagnostic, Severity};
use clap::{Args, ValueEnum};
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::{Format, render};

#[derive(Clone, Copy, Deserialize, Eq, PartialEq, Serialize, ValueEnum)]
enum ReviewRule {
    #[serde(rename = "REVIEWER_REQUIREMENTS")]
    #[value(name = "REVIEWER_REQUIREMENTS")]
    Reviewer,
    #[serde(rename = "COMMIT_REVIEW_REQUIREMENTS")]
    #[value(name = "COMMIT_REVIEW_REQUIREMENTS")]
    CommitReview,
    #[serde(rename = "COMMIT_MESSAGE_REQUIREMENTS")]
    #[value(name = "COMMIT_MESSAGE_REQUIREMENTS")]
    CommitMessage,
}

impl ReviewRule {
    fn details(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Reviewer => (
                "REVIEWER_REQUIREMENTS",
                "Reviewer requirements need an explicit repository decision.",
                "Record how the repository specifies review and re-review, reviewer configuration, session reuse, and read-only access.",
            ),
            Self::CommitReview => (
                "COMMIT_REVIEW_REQUIREMENTS",
                "Review of the staged change needs an explicit repository decision.",
                "Before committing, have the AI request independent review of git diff --cached for one work unit. Commit only after PASS on the same staged change. Stop and report BLOCK. Git hooks can remind but should not start the review.",
            ),
            Self::CommitMessage => (
                "COMMIT_MESSAGE_REQUIREMENTS",
                "Commit message checking needs an explicit repository decision.",
                "Configure the project's commit-msg hook to check that Abstraction:, Algorithm:, Organization:, and Invariant: each occur once in order with non-empty content.",
            ),
        }
    }
}

#[derive(Args)]
pub(crate) struct ReviewWorkflowArgs {
    /// Select a reminder. Defaults to REVIEWER_REQUIREMENTS.
    #[arg(long, value_enum, conflicts_with = "exempt")]
    rule: Option<ReviewRule>,
    /// Record an exemption for the selected workflow reminder.
    #[arg(long, requires = "reason", value_enum)]
    exempt: Option<ReviewRule>,
    /// Explain how the repository handles the selected requirement.
    #[arg(long, requires = "exempt")]
    reason: Option<String>,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ReviewExemption {
    rule: ReviewRule,
    reason: String,
}

#[derive(Deserialize, Serialize)]
#[serde(untagged)]
enum ExemptionFile {
    Legacy(ReviewExemption),
    Records(Vec<ReviewExemption>),
}

pub(crate) fn run_review_workflow(args: ReviewWorkflowArgs) -> io::Result<bool> {
    let root = Worktree::root()?;
    let path = root.join("boring.lock");
    let rule = args.exempt.or(args.rule).unwrap_or(ReviewRule::Reviewer);
    let records = match args.reason {
        Some(reason) => {
            let record = ReviewExemption {
                rule,
                reason: reason.trim().into(),
            };
            validate(&record)?;
            record_exemption(&root, &path, record)?
        }
        None => read_exemptions(&path)?,
    };
    let exemption = records.iter().find(|entry| entry.rule == rule);
    let unmet = exemption.is_none();
    let (id, cause, remedy) = rule.details();
    let finding = Diagnostic {
        rule: id,
        path: Path::new("."),
        line: 1,
        severity: if unmet {
            Severity::Review
        } else {
            Severity::Exempt
        },
        cause: cause.into(),
        remedy,
        exemption_reason: exemption.map(|entry| entry.reason.as_str()),
    };
    render(io::stdout().lock(), args.format, &[finding])?;
    Ok(unmet)
}

fn validate(record: &ReviewExemption) -> io::Result<()> {
    let visible_reason = record.reason.chars().any(|character| {
        // Unicode classifies Hangul fillers as letters although they render blank.
        character.is_alphanumeric()
            && !matches!(character, '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}')
    });
    if !visible_reason {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "boring.lock requires a reason containing a visible letter or number",
        ));
    }
    Ok(())
}

fn read_exemptions(path: &Path) -> io::Result<Vec<ReviewExemption>> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Err(io::Error::other("boring.lock must be a regular file")),
        Err(error) => return Err(error),
    }
    let records = match serde_json::from_reader(BufReader::new(File::open(path)?))? {
        ExemptionFile::Legacy(record) => vec![record],
        ExemptionFile::Records(records) => records,
    };
    for (index, record) in records.iter().enumerate() {
        validate(record)?;
        if records[..index]
            .iter()
            .any(|earlier| earlier.rule == record.rule)
        {
            return Err(io::Error::other("boring.lock repeats a workflow rule"));
        }
    }
    Ok(records)
}

fn record_exemption(
    root: &Path,
    path: &Path,
    record: ReviewExemption,
) -> io::Result<Vec<ReviewExemption>> {
    // Serialize writers in Git metadata, then replace a complete repository record.
    let guard = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(Worktree::git_dir(root)?.join("boring-review-workflow.lock"))?;
    guard.lock()?;
    let mut records = read_exemptions(path)?;
    if let Some(existing) = records.iter().find(|entry| entry.rule == record.rule) {
        if existing.reason == record.reason {
            return Ok(records);
        }
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "boring.lock already has a different reason for this rule; remove that exemption first",
        ));
    }
    records.push(record);
    let mut pending = NamedTempFile::new_in(root)?;
    serde_json::to_writer_pretty(&mut pending, &records)?;
    writeln!(pending)?;
    pending.as_file().sync_all()?;
    pending.persist(path).map_err(|error| error.error)?;
    Ok(records)
}
