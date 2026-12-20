mod test_support_for_cli;

use serde_json::Value;
use std::process::Command;
use test_support_for_cli::Fixture;

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let output = project.run(
        "check",
        &[args, &["--rule", "77", "--format", "json"]].concat(),
    );
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn sites(rows: &[Value]) -> Vec<(&str, u64)> {
    rows.iter()
        .map(|row| (row["path"].as_str().unwrap(), row["line"].as_u64().unwrap()))
        .collect()
}

#[test]
fn explicit_schema_changes_are_reviewed_at_their_actual_source() {
    let project = Fixture::from_project("schema-changes-require-migrations");
    let rows = check(&project, &[], 1);
    let expected = [("operations.rs", 2)]
        .into_iter()
        .chain([1, 2, 3, 4, 5, 6, 7, 8, 9, 12, 21, 22, 23].map(|line| ("operations.sql", line)))
        .chain([
            ("src/databases/mutation/migrations/create.sql", 1),
            ("tests/databases/query/migrations/setup.sql", 1),
            ("tests/migrations/setup.sql", 1),
        ])
        .collect::<Vec<_>>();
    assert_eq!(sites(&rows), expected, "{rows:?}");
    let reason = project.run(
        "exempt",
        &[
            "77",
            "--file",
            "operations.rs",
            "--reason",
            "This fixture holds a compatibility DDL statement.",
        ],
    );
    assert!(reason.status.success(), "{reason:?}");
    assert_eq!(check(&project, &[], 1)[0]["severity"], "exempt");
}

#[test]
fn staged_ddl_is_checked_without_reading_the_worktree_fix() {
    let project = Fixture::from_project("schema-changes-require-migrations");
    let output = Command::new("git")
        .current_dir(project.path())
        .args(["add", "operations.rs", "migrations/0001_create.sql"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    project.write("operations.rs", "fn create() {}\n");
    let rows = check(&project, &["--staged"], 1);
    assert_eq!(sites(&rows), [("operations.rs", 2)]);
}
