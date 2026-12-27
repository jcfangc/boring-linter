//! Vary lock evidence independently of terminal and JSON status names.
use super::*;
const REPOSITORY: &str = "repository";
const SINGLE_RULE: usize = 1;

pub(super) fn stale(number: u16, recorded: &str, count: usize) -> Severity {
    Severity::Stale(Box::new(LockEvidence {
        number,
        kind: REPOSITORY,
        path: PathBuf::default(),
        recorded: recorded.into(),
        current: None,
        stale_entries: count,
        affected_rules: SINGLE_RULE,
        changed_inputs: None,
    }))
}
