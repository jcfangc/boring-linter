//! Select repository reminders from explicit choices and project evidence.
use crate::database::DatabaseSources;
use boring_linter::{Diagnostic, Severity, rust};
use std::path::Path;

const PYTHON_PROPERTIES: u16 = 28;
const TEST_PLACEMENT: u16 = 44;
const RUST_PROPERTIES: u16 = 49;
const STREAMING: u16 = 52;
const ISOLATION: u16 = 67;
const SQLX_TEST: u16 = 72;
const SHARED_MODULES: u16 = 74;
const OFFLINE_WORKFLOW: u16 = 76;
const MIGRATION_VALIDATION: u16 = 79;
const RECURSIVE_DELETION_POLICY: u16 = 106;
const REVIEW_BLOCK_REGRESSION: u16 = 107;
const PYPROJECT: &str = "pyproject.toml";
const PYTHON: &str = "py";
const ROOT: &str = ".";
const FIRST: usize = 1;

pub(crate) fn enabled(
    worktree: &boring_linter::git_worktree::Worktree,
    paths: &[&Path],
    rules: &[u16],
    restrict: bool,
    rust_project: bool,
    database: &DatabaseSources,
    database_tests: &rust::DatabaseTestReview,
) -> Vec<u16> {
    let defaults = rules.is_empty();
    let python_project = defaults
        && worktree.root.join(PYPROJECT).is_file()
        && paths
            .iter()
            .any(|path| path.extension().is_some_and(|ext| ext == PYTHON));
    // Local SQL explanations cannot settle the repository's isolation policy.
    let has_database = database.sql || database.sqlx || !database_tests.enabled.is_empty();
    // An explicit choice can request a convention even before the first source exists.
    let convention = |number, applicable| {
        // Defaults use project evidence. Explicit lists include only the requested conventions.
        (rules.contains(&number) || (defaults && applicable)).then_some(number)
    };
    // SQLx workflows require concrete dependencies or migrations even with a selector.
    let workflow = |number, evidence: bool| {
        // Avoid imposing a database lifecycle on an unrelated workspace.
        (evidence && (defaults || rules.contains(&number))).then_some(number)
    };
    // boring:reason[24] The CLI merges this ordered subset of repository reminders with project checks.
    [
        convention(PYTHON_PROPERTIES, python_project),
        convention(TEST_PLACEMENT, rust_project),
        convention(RUST_PROPERTIES, rust_project),
        convention(STREAMING, rust_project),
        convention(ISOLATION, has_database),
        workflow(SQLX_TEST, database_tests.sqlx_dependency),
        convention(SHARED_MODULES, !restrict),
        workflow(OFFLINE_WORKFLOW, database_tests.sqlx_dependency),
        workflow(MIGRATION_VALIDATION, database_tests.sqlx_migrations),
        convention(RECURSIVE_DELETION_POLICY, !restrict),
        convention(REVIEW_BLOCK_REGRESSION, !restrict),
    ]
    .into_iter()
    .flatten()
    .collect()
}

pub(crate) fn finding(number: u16) -> Diagnostic<'static> {
    let rule = crate::rules::by_number(number).unwrap();
    Diagnostic {
        rule: rule.code,
        path: Path::new(ROOT),
        line: FIRST,
        severity: Severity::Review,
        cause: rule.title.into(),
        remedy: rule.requirements,
        exemption_reason: None,
    }
}

#[cfg(test)]
mod tests_for_enabled;
#[cfg(test)]
mod tests_for_finding;
