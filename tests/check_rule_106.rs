//! A repository convention never grants permission to delete a tree.
pub mod cli;
use cli::Fixture;

const CASE: &str = "indirect-deletion";
const RULE: &str = "106";
const BOTH: &str = "99,106";
const PATH: &str = "cleanup.py";
const POLICY: &str = "AGENTS.md";
const TEXT: &str = "Do not recursively delete trees via traversal, subprocesses or third-party code. Preserve unexpected contents and report them to the isolated environment owner.";
const LEVEL: &str = "severity";
const REVIEW: &str = "review";
const EXEMPT: &str = "exempt";
const ERROR: &str = "error";
const SOURCE: u64 = 99;
const REMINDER: u64 = 106;
const ONLY: &[&str] = &[cli::RULE_FLAG, RULE];

#[test]
fn repository_confirmation_cannot_suppress_recursive_deletion() {
    let project = Fixture::from_project(CASE);
    let rows = project.check_json(&[], cli::FINDINGS);
    assert!(
        rows.iter()
            .any(|r| r[cli::RULE_NUMBER_KEY] == REMINDER && r[LEVEL] == REVIEW)
    );
    project.create(POLICY, TEXT);
    assert!(
        project
            .check_json(ONLY, cli::FINDINGS)
            .iter()
            .any(|r| r[LEVEL] == REVIEW)
    );
    let bad = project.run(
        cli::EXEMPT,
        &[RULE, cli::FILE_FLAG, PATH, cli::REASON_FLAG, TEXT],
    );
    assert!(!bad.status.success());
    let saved = project.run(
        cli::EXEMPT,
        &[RULE, cli::REPOSITORY_FLAG, cli::REASON_FLAG, TEXT],
    );
    assert!(saved.status.success(), "{saved:?}");
    let rows = project.check_json(&[cli::RULE_FLAG, BOTH], cli::FINDINGS);
    assert!(
        rows.iter()
            .any(|r| r[cli::RULE_NUMBER_KEY] == REMINDER && r[LEVEL] == EXEMPT)
    );
    assert!(
        rows.iter()
            .any(|r| r[cli::RULE_NUMBER_KEY] == SOURCE && r[LEVEL] == ERROR)
    );
    let fresh = Fixture::from_project(CASE);
    assert!(
        fresh
            .check_json(ONLY, cli::FINDINGS)
            .iter()
            .any(|r| r[LEVEL] == REVIEW)
    );
}
