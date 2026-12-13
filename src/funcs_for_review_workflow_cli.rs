use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Write};
use std::path::Path;

use boring_linter::git_worktree::Worktree;
use boring_linter::{Diagnostic, Severity};
use clap::{Args, ValueEnum};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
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
    fn fingerprint(self) -> String {
        let (id, statement, requirements) = self.details();
        rule_fingerprint([id, statement, requirements])
    }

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

fn rule_fingerprint(parts: [&str; 3]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    format!("{:x}", hash.finalize())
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
    fingerprint: String,
    reason: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyExemption {
    rule: ReviewRule,
    reason: String,
}

// Pin the exact reviewer rule v0.2.0 used when it recorded unversioned reasons.
const LEGACY_REVIEWER_FINGERPRINT: &str =
    "117c943521a5b69090b66031da14469497b2032377bb0b4a65f068f31dd544d5";

#[derive(Deserialize)]
#[serde(untagged)]
enum ExemptionFile {
    Legacy(LegacyExemption),
    Records(Vec<ReviewExemption>),
}

pub(crate) fn run_review_workflow(args: ReviewWorkflowArgs) -> io::Result<bool> {
    let root = Worktree::root()?;
    let path = root.join("boring.lock");
    let rule = args.exempt.or(args.rule).unwrap_or(ReviewRule::Reviewer);
    let fingerprint = rule.fingerprint();
    let records = match args.reason {
        Some(reason) => {
            let record = ReviewExemption {
                rule,
                fingerprint: fingerprint.clone(),
                reason: reason.trim().into(),
            };
            validate(&record)?;
            record_exemption(&root, &path, record)?
        }
        None => read_exemptions(&path)?,
    };
    let previous = records.iter().find(|entry| entry.rule == rule);
    let exemption = previous.filter(|entry| entry.fingerprint == fingerprint);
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
        cause: if unmet && previous.is_some() {
            format!("{cause} The rule changed since its exemption was recorded.")
        } else {
            cause.into()
        },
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
    if record.fingerprint.len() != 64
        || !record
            .fingerprint
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
    {
        return Err(io::Error::other(
            "boring.lock requires a SHA-256 rule fingerprint",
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
        ExemptionFile::Legacy(record) if record.rule == ReviewRule::Reviewer => {
            vec![ReviewExemption {
                rule: record.rule,
                fingerprint: LEGACY_REVIEWER_FINGERPRINT.into(),
                reason: record.reason,
            }]
        }
        ExemptionFile::Legacy(_) => {
            return Err(io::Error::other(
                "only the v0.2.0 reviewer rule supports a legacy exemption",
            ));
        }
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
    if let Some(existing) = records.iter_mut().find(|entry| entry.rule == record.rule) {
        if existing.fingerprint == record.fingerprint {
            if existing.reason == record.reason {
                return Ok(records);
            }
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "boring.lock already has a different reason for this rule; remove that exemption first",
            ));
        }
        *existing = record;
    } else {
        records.push(record);
    }
    let mut pending = NamedTempFile::new_in(root)?;
    serde_json::to_writer_pretty(&mut pending, &records)?;
    writeln!(pending)?;
    pending.as_file().sync_all()?;
    pending.persist(path).map_err(|error| error.error)?;
    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::rule_fingerprint;

    #[test]
    fn one_literal_character_changes_the_rule_fingerprint() {
        assert_ne!(
            rule_fingerprint(["RULE", "Use this pattern", "^item+$"]),
            rule_fingerprint(["RULE", "Use this pattern", "^item*$"])
        );
    }
}
