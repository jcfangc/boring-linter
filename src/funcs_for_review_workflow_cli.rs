use std::fs::{self, File};
use std::io::{self, BufReader, Write};
use std::path::Path;

use boring_linter::git_worktree::Worktree;
use boring_linter::{Diagnostic, Severity};
use clap::Args;
use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::{Format, render};

const RULE: &str = "REVIEWER_REQUIREMENTS";

#[derive(Args)]
pub(crate) struct ReviewWorkflowArgs {
    /// Record an exemption for the repository-level reviewer reminder.
    #[arg(long, requires = "reason", value_parser = [RULE])]
    exempt: Option<String>,
    /// Explain how the repository makes its reviewer requirements explicit.
    #[arg(long, requires = "exempt")]
    reason: Option<String>,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ReviewExemption {
    rule: String,
    reason: String,
}

pub(crate) fn run_review_workflow(args: ReviewWorkflowArgs) -> io::Result<bool> {
    let root = Worktree::root()?;
    let path = root.join("boring.lock");
    let exemption = match args.reason {
        Some(reason) => {
            let record = ReviewExemption {
                rule: RULE.into(),
                reason: reason.trim().into(),
            };
            validate(&record)?;
            Some(record_exemption(&path, record)?)
        }
        None => read_exemption(&path)?,
    };
    let unmet = exemption.is_none();
    let finding = Diagnostic {
        rule: RULE,
        path: Path::new("."),
        line: 1,
        severity: if unmet {
            Severity::Review
        } else {
            Severity::Exempt
        },
        cause: "Reviewer requirements need an explicit repository decision.".into(),
        remedy: "Record how the repository specifies review and re-review, reviewer configuration, session reuse, and read-only access.",
        exemption_reason: exemption.as_ref().map(|entry| entry.reason.as_str()),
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
    if record.rule != RULE || !visible_reason {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "boring.lock requires the reviewer rule ID and a reason containing a visible letter or number",
        ));
    }
    Ok(())
}

fn read_exemption(path: &Path) -> io::Result<Option<ReviewExemption>> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Err(io::Error::other("boring.lock must be a regular file")),
        Err(error) => return Err(error),
    }
    let record = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    validate(&record)?;
    Ok(Some(record))
}

fn record_exemption(path: &Path, record: ReviewExemption) -> io::Result<ReviewExemption> {
    let directory = path.parent().expect("repository lock has a parent");
    if let Some(existing) = read_exemption(path)? {
        return compare_reason(existing, &record);
    }
    let mut pending = NamedTempFile::new_in(directory)?;
    serde_json::to_writer_pretty(&mut pending, &record)?;
    writeln!(pending)?;
    pending.as_file().sync_all()?;
    match pending.persist_noclobber(path) {
        Ok(_) => Ok(record),
        Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => {
            let existing = read_exemption(path)?
                .ok_or_else(|| io::Error::other("boring.lock disappeared during recording"))?;
            compare_reason(existing, &record)
        }
        Err(error) => Err(error.error),
    }
}

fn compare_reason(
    existing: ReviewExemption,
    requested: &ReviewExemption,
) -> io::Result<ReviewExemption> {
    if existing.reason == requested.reason {
        return Ok(existing);
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "boring.lock already records a different reason; remove the existing exemption first",
    ))
}
