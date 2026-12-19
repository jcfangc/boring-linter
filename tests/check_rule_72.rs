mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

const REASON: &str = "Cargo's runner starts a disposable database for database tests, waits for readiness, forwards the status and removes its resources after execution.";

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let output = project.run("check", &[args, &["--format", "json"]].concat());
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn reminders(rows: &[Value]) -> Vec<&Value> {
    rows.iter().filter(|row| row["rule_number"] == 72).collect()
}

#[test]
fn actual_workspace_dependencies_activate_one_reminder_even_with_a_runner() {
    let project = Fixture::from_project("workspace-sqlx-dependency");
    let rows = check(&project, &["--rule", "72"], 1);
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
    assert_eq!(reminders(&check(&project, &[], 1)).len(), 1);
    assert_eq!(
        reminders(&check(&project, &["--rule", "72", "orchard/src/lib.rs"], 1)).len(),
        1
    );
    assert!(check(&project, &["--rule", "53"], 0).is_empty());
}

#[test]
fn unused_workspace_and_renamed_non_sqlx_dependencies_do_not_activate() {
    let project = Fixture::from_project("unused-workspace-and-lookalike-dependencies");
    assert!(check(&project, &["--rule", "72"], 0).is_empty());
    assert!(reminders(&check(&project, &[], 1)).is_empty());
}

#[test]
fn optional_dependency_requires_explicit_repository_reason_and_cleans_up() {
    let project = Fixture::from_project("direct-optional-sqlx-dependency");
    assert_eq!(check(&project, &["--rule", "72"], 1).len(), 1);
    for scope in [["--file", "src/lib.rs"].as_slice(), &["--directory", "src"]] {
        let args = [&["72"][..], scope, &["--reason", REASON]].concat();
        assert_eq!(project.run("exempt", &args).status.code(), Some(2));
        assert!(!project.path().join("boring.lock").exists());
    }
    let accepted = project.run("exempt", &["72", "--repository", "--reason", REASON]);
    assert!(accepted.status.success(), "{accepted:?}");
    let rows = check(&project, &["--rule", "72"], 0);
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows[0]["exemption_reason"], REASON);
    let output = project.run("check", &["--rule", "72", "--staged"]);
    assert_eq!(output.status.code(), Some(2));
    let path = project.path().to_owned();
    drop(project);
    assert!(!path.exists());
    let fresh = Fixture::from_project("direct-optional-sqlx-dependency");
    assert!(!fresh.path().join("boring.lock").exists());
    assert_eq!(check(&fresh, &["--rule", "72"], 1)[0]["severity"], "review");
}
