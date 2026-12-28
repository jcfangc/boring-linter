use std::path::{Path, PathBuf};

use serde::Serialize;

mod config;
pub use config::Config;
pub mod consts;
pub mod file_operations;
pub mod general;
pub mod git_worktree;
pub mod python;
pub mod rust;

const STALE_JSON: &str = "stale";
const STALE_LABEL: &str = "STALE";
const REVIEW: &str = "review";
const EXEMPT: &str = "exempt";
const ERROR: &str = "error";

/// Details required to review a previous decision against current rule inputs.
#[derive(Serialize)]
pub struct LockEvidence {
    pub number: u16,
    pub kind: &'static str,
    pub path: PathBuf,
    pub recorded: String,
    pub current: Option<String>,
    pub stale_entries: usize,
    pub affected_rules: usize,
    pub changed_inputs: Option<Vec<String>>,
}

/// A stale decision keeps its evidence separate from the printable severity.
pub enum Severity {
    Review,
    Stale(Box<LockEvidence>),
    Exempt,
    Error,
}

impl Serialize for Severity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Machine-readable status remains lowercase even when the terminal emphasizes it.
        serializer.serialize_str(match self {
            // Serialize only the status here. The renderer emits the evidence separately.
            Self::Stale(_) => STALE_JSON,
            // All other labels already use their JSON spelling.
            _ => self.label(),
        })
    }
}

impl Severity {
    pub fn label(&self) -> &'static str {
        // Keep stale approvals visually distinct from fresh findings.
        match self {
            // A previous decision requires a new confirmation.
            Self::Stale(_) => STALE_LABEL,
            // An open finding needs a decision.
            Self::Review => REVIEW,
            // The current fingerprint matches a recorded decision.
            Self::Exempt => EXEMPT,
            // An execution failure prevented a complete review.
            Self::Error => ERROR,
        }
    }
}

/// Findings borrow paths and existing reasons for the lifetime of a scan.
#[derive(Serialize)]
pub struct Diagnostic<'a> {
    pub rule: &'static str,
    pub path: &'a Path,
    pub line: usize,
    pub severity: Severity,
    pub cause: String,
    pub remedy: &'static str,
    pub exemption_reason: Option<&'a str>,
}

mod rule_requirements {
    include!(concat!(
        env!("OUT_DIR"),
        "/",
        env!("BORING_RULE_REQUIREMENTS")
    ));
}

#[cfg(test)]
mod test_support_for_severity;
#[cfg(test)]
mod tests_for_label;
#[cfg(test)]
mod tests_for_serialize;
