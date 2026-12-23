mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

fn check(project: &Fixture, status: i32) -> Vec<Value> {
    let output = project.run("check", &["--rule", "79", "--format", "json"]);
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn sqlx_dependency_and_migrations_activate_native_validation_reminder() {
    let project = Fixture::from_project("native-sqlx-migration-source");
    let rows = check(&project, 1);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["rule_number"], 79);
    assert_eq!(rows[0]["path"], ".");
    let remedy = rows[0]["remedy"].as_str().unwrap();
    assert!(remedy.contains("project's own SQLx"));
    assert!(remedy.contains("Migrator::new"));
    // SQLx, including its version-specific filename behavior, owns validation.
    // The intentionally invalid-looking fixture name cannot add another warning.
    assert_eq!(rows[0]["severity"], "review");
    let default = project.run("check", &["--format", "json"]);
    assert_eq!(default.status.code(), Some(1), "{default:?}");
    let default_rows: Vec<Value> = serde_json::from_slice(&default.stdout).unwrap();
    assert_eq!(
        default_rows
            .iter()
            .filter(|row| row["rule_number"] == 79)
            .count(),
        1
    );
    let reason = "Our migration tests use the project's SQLx resolver and compare native versions against the frozen main snapshot.";
    assert!(
        project
            .run("exempt", &["76", "--repository", "--reason", reason])
            .status
            .success()
    );
    assert_eq!(check(&project, 1)[0]["severity"], "review");
    let invalid = project.run(
        "exempt",
        &["79", "--file", "orchard/Cargo.toml", "--reason", reason],
    );
    assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
    let saved = project.run("exempt", &["79", "--repository", "--reason", reason]);
    assert!(saved.status.success(), "{saved:?}");
    assert_eq!(check(&project, 0)[0]["exemption_reason"], reason);
    assert_eq!(
        project
            .run("check", &["--rule", "79", "--staged"])
            .status
            .code(),
        Some(2)
    );

    let manifest = project.read("Cargo.toml");
    project.write(
        "Cargo.toml",
        manifest.replace("package = \"sqlx\"", "package = \"serde\""),
    );
    assert!(check(&project, 0).is_empty());
    let root = project.path().to_owned();
    drop(project);
    assert!(!root.exists());
}
