//! Select Cargo database obligations separately from file-level SQL checks.
use boring_linter::{git_worktree::Worktree, rust};
pub(crate) fn review(
    worktree: &Worktree,
    restrict: bool,
    rules: &[u16],
    skip: &[std::path::PathBuf],
) -> std::io::Result<rust::DatabaseTestReview> {
    // Full checks and SQLx entry points both need the workspace package inventory.
    if rules.is_empty()
        || rules
            .iter()
            .any(|n| rust::DATABASE_TEST_RULES.contains(n) || matches!(*n, 72 | 76 | 79 | 97))
    {
        // Keep excluded paths outside counterpart discovery even for a single selected operation.
        rust::DatabaseTestReview::inspect(worktree, restrict, rules, skip)
    // Unrelated rules must work without Cargo metadata.
    } else {
        // No database obligations contribute to this report.
        Ok(rust::DatabaseTestReview::default())
    }
}

#[cfg(test)]
mod tests_for_review;
