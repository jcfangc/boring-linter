mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

const DATABASE: &str = "one-reminder-for-database-evidence";
const REASON: &str = "CI runs tests with disposable databases, separate credentials and synthetic data. Deploy only reads the results.";

fn diagnostics(project: &Fixture, command: &str, args: &[&str], status: i32) -> Vec<Value> {
    let output = project.run(command, &[args, &["--format", "json"]].concat());
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn assert_reminder(rows: &[Value], reason: Option<&str>) {
    let mut matches = rows.iter().filter(|row| row["rule_number"] == 67);
    let row = matches.next().unwrap_or_else(|| panic!("{rows:?}"));
    assert!(matches.next().is_none(), "{rows:?}");
    assert_eq!(row["rule"], "DATABASE_TEST_ISOLATION");
    assert_eq!(row["path"], ".");
    assert!(
        row["remedy"]
            .as_str()
            .unwrap()
            .contains("Deploy may gate on results but must not run tests or manage their database")
    );
    assert_eq!(
        row["severity"],
        if reason.is_some() { "exempt" } else { "review" }
    );
    assert_eq!(row["exemption_reason"].as_str(), reason);
}

#[test]
fn each_database_signal_activates_one_repository_reminder() {
    let project = Fixture::from_project(DATABASE);
    for path in [
        "list.sql",
        "runtime.rs",
        "imports.rs",
        "extern.rs",
        "file_macro.rs",
        "test.rs",
        "src/databases/query/apples/find.rs",
        "migrations/0001_init.sql",
    ] {
        let rows = diagnostics(&project, "check", &[path], 1);
        assert_reminder(&rows, None);
        assert!(rows.iter().all(|row| row["rule_number"] != 66));
    }
    assert_reminder(&diagnostics(&project, "check", &[], 1), None);
    let selected = diagnostics(&project, "check", &["--rule", "55,62"], 1);
    assert!(selected.iter().all(|row| row["rule_number"] != 67));
}

#[test]
fn source_text_does_not_trigger_isolation_but_explicit_selection_does() {
    let project = Fixture::from_project("ignore-database-words-in-source");
    let output = project.run("check", &["--format", "json"]);
    assert!(matches!(output.status.code(), Some(0 | 1)), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert!(rows.iter().all(|row| row["rule_number"] != 67));
    for command in ["check", "check-review-workflow"] {
        let rows = diagnostics(&project, command, &["--rule", "67"], 1);
        assert_reminder(&rows, None);
    }
    let staged = project.run("check", &["--staged", "--rule", "67", "--format", "json"]);
    assert_eq!(staged.status.code(), Some(2), "{staged:?}");
    assert!(staged.stdout.is_empty());
}

#[test]
fn isolation_requires_a_repository_reason_and_never_waives_sql_or_migration_tests() {
    let project = Fixture::from_project(DATABASE);
    for args in [
        &["67", "--directory", "migrations", "--reason", REASON][..],
        &["67", "--file", "list.sql", "--reason", REASON],
        &["67", "--repository", "--reason", "  "],
    ] {
        let rejected = project.run("exempt", args);
        assert_eq!(rejected.status.code(), Some(2), "{rejected:?}");
        assert!(!project.path().join("boring.lock").exists());
    }
    let accepted = project.run("exempt", &["67", "--repository", "--reason", REASON]);
    assert!(accepted.status.success(), "{accepted:?}");
    for command in ["check", "check-review-workflow"] {
        let rows = diagnostics(&project, command, &["--rule", "67"], 0);
        assert_reminder(&rows, Some(REASON));
    }
    let rows = diagnostics(&project, "check", &[], 1);
    assert_reminder(&rows, Some(REASON));
    for rule in [55, 61, 62, 63] {
        assert!(
            rows.iter()
                .any(|row| row["rule_number"] == rule && row["severity"] == "review"),
            "{rows:?}"
        );
    }

    let path = project.path().to_owned();
    drop(project);
    assert!(!path.exists());
    let fresh = Fixture::from_project(DATABASE);
    assert!(!fresh.path().join("boring.lock").exists());
    assert_reminder(&diagnostics(&fresh, "check", &[], 1), None);
}
