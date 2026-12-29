//! A checked-in policy is evidence for a reviewer. Only explicit confirmation settles rule 107.
pub mod cli;
use cli::Fixture;
const CASE: &str = "block-regression-policy";
const RULE: &str = "107";
const BOTH: &str = "106,107";
const POLICY: &str = "AGENTS.md";
const REASON: &str =
    "AGENTS.md requires a failing reproducer, a passing fix and review of nearby variants.";
const ONLY: &[&str] = &[cli::RULE_FLAG, RULE];
const NUMBER: u64 = 107;
const OTHER: u64 = 106;
const LEVEL: &str = "severity";
const REVIEW: &str = "review";
const EXEMPT: &str = "exempt";
const REMEDY: &str = "remedy";
const BLOCK: &str = "BLOCK";

#[test]
fn block_policy_requires_specific_repository_confirmation() {
    let project = Fixture::from_project(CASE);
    let rows = project.check_json(&[], cli::FINDINGS);
    let row = rows
        .iter()
        .find(|r| r[cli::RULE_NUMBER_KEY] == NUMBER)
        .expect(BLOCK);
    assert_eq!(row[LEVEL], REVIEW);
    let advice = row[REMEDY].as_str().unwrap();
    assert!(advice.contains(POLICY) && advice.contains(BLOCK));
    assert!(project.check_json(&[POLICY], cli::SUCCESS).is_empty());
    let invalid = project.run(
        cli::EXEMPT,
        &[RULE, cli::FILE_FLAG, POLICY, cli::REASON_FLAG, REASON],
    );
    assert!(!invalid.status.success());
    assert!(
        project
            .check_json(ONLY, cli::FINDINGS)
            .iter()
            .any(|r| r[LEVEL] == REVIEW)
    );
    let saved = project.run(
        cli::EXEMPT,
        &[RULE, cli::REPOSITORY_FLAG, cli::REASON_FLAG, REASON],
    );
    assert!(saved.status.success(), "{saved:?}");
    let confirmed = project.check_json(ONLY, cli::SUCCESS);
    assert!(
        confirmed
            .iter()
            .any(|r| r[cli::RULE_NUMBER_KEY] == NUMBER && r[LEVEL] == EXEMPT)
    );
    let both = project.check_json(&[cli::RULE_FLAG, BOTH], cli::FINDINGS);
    assert!(
        both.iter()
            .any(|r| r[cli::RULE_NUMBER_KEY] == OTHER && r[LEVEL] == REVIEW)
    );
    let path = project.path().to_owned();
    drop(project);
    assert!(!path.exists());
    let fresh = Fixture::from_project(CASE);
    assert!(
        fresh
            .check_json(ONLY, cli::FINDINGS)
            .iter()
            .any(|r| r[LEVEL] == REVIEW)
    );
}
