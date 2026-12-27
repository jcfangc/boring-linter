pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_DIRECT_OPTIONAL_SQLX_DEPENDENCY: &str = "direct-optional-sqlx-dependency";
const CASE_UNUSED_WORKSPACE_AND_LOOKALIKE_DEPENDENCIES: &str =
    "unused-workspace-and-lookalike-dependencies";
const CASE_WORKSPACE_SQLX_DEPENDENCY: &str = "workspace-sqlx-dependency";
const RULE_72: &str = "72";

const REASON: &str = "Cargo's runner starts a disposable database for database tests, waits for readiness, forwards the status and removes its resources after execution.";

fn reminder_count(rows: &[Value]) -> usize {
    rows.iter()
        .filter(|row| row[cli::RULE_NUMBER_KEY] == CHECKED_RULE)
        .count()
}

const CHECKED_RULE: u64 = 72;

#[test]
fn actual_workspace_dependencies_activate_one_reminder_even_with_a_runner() {
    let project = Fixture::from_project(CASE_WORKSPACE_SQLX_DEPENDENCY);
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_72], cli::FINDINGS);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["rule"], "SQLX_TEST_ENTRYPOINT");
    assert_eq!(rows[0]["path"], ".");
    assert_eq!(rows[0]["severity"], "review");
    assert!(
        rows[0]["remedy"]
            .as_str()
            .unwrap()
            .contains("cargo test --workspace")
    );
    assert_eq!(reminder_count(&project.check_json(&[], 1)), 1);
    assert_eq!(
        reminder_count(&project.check_json(&["--rule", "72", "orchard/src/lib.rs"], 1)),
        1
    );
    assert!(project.check_json(&["--rule", "53"], 0).is_empty());
}

#[test]
fn unused_workspace_and_renamed_non_sqlx_dependencies_do_not_activate() {
    let project = Fixture::from_project(CASE_UNUSED_WORKSPACE_AND_LOOKALIKE_DEPENDENCIES);
    assert!(project.check_json(&["--rule", "72"], 0).is_empty());
    assert_eq!(reminder_count(&project.check_json(&[], 1)), 0);
}

#[test]
fn optional_dependency_requires_explicit_repository_reason_and_cleans_up() {
    let project = Fixture::from_project(CASE_DIRECT_OPTIONAL_SQLX_DEPENDENCY);
    assert_eq!(project.check_json(&["--rule", "72"], 1).len(), 1);
    // Runner setup belongs to the repository even when SQLx is used by one member.
    for scope in [
        [cli::FILE_FLAG, cli::LIBRARY_ROOT].as_slice(),
        &[cli::DIRECTORY_FLAG, cli::SOURCE_DIR],
    ] {
        // Pass the same explanation to isolate scope validation.
        let args = [&[RULE_72][..], scope, &[cli::REASON_FLAG, REASON]].concat();
        assert_eq!(project.run("exempt", &args).status.code(), Some(2));
        assert!(!project.path().join("boring.lock").exists());
    }
    let accepted = project.run(
        cli::EXEMPT,
        &[RULE_72, cli::REPOSITORY_FLAG, cli::REASON_FLAG, REASON],
    );
    assert!(accepted.status.success(), "{accepted:?}");
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_72], cli::SUCCESS);
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows[0]["exemption_reason"], REASON);
    let output = project.run(cli::CHECK, &[cli::RULE_FLAG, RULE_72, cli::STAGED_FLAG]);
    assert_eq!(output.status.code(), Some(2));
    let path = project.path().to_owned();
    drop(project);
    assert!(!path.exists());
    let fresh = Fixture::from_project(CASE_DIRECT_OPTIONAL_SQLX_DEPENDENCY);
    assert!(!fresh.path().join("boring.lock").exists());
    assert_eq!(
        fresh.check_json(&["--rule", "72"], 1)[0]["severity"],
        "review"
    );
}
