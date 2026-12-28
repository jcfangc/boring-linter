pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_NATIVE_SQLX_MIGRATION_SOURCE: &str = "native-sqlx-migration-source";
const ORCHARD_CARGO_TOML: &str = "orchard/Cargo.toml";
const PACKAGE_SERDE: &str = "package = \"serde\"";
const PACKAGE_SQLX: &str = "package = \"sqlx\"";
const REASON_OUR_MIGRATION_TESTS_USE_THE_PROJECT_S: &str = "Our migration tests use the project's SQLx resolver and compare native versions against the frozen main snapshot.";
const RULE_79: &str = "79";

fn check(project: &Fixture, status: i32) -> Vec<Value> {
    let output = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_79, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(status), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn sqlx_dependency_and_migrations_activate_native_validation_reminder() {
    let project = Fixture::from_project(CASE_NATIVE_SQLX_MIGRATION_SOURCE);
    let rows = check(&project, cli::FINDINGS);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["rule_number"], 79);
    assert_eq!(rows[0]["path"], ".");
    let remedy = rows.first().unwrap()[cli::REMEDY_KEY].as_str().unwrap();
    assert!(remedy.contains("project's own SQLx"));
    assert!(remedy.contains("Migrator::new"));
    // SQLx, including its version-specific filename behavior, owns validation.
    // The intentionally invalid-looking fixture name cannot add another warning.
    assert_eq!(rows[0]["severity"], "review");
    let default = project.run(cli::CHECK, cli::JSON_OUTPUT);
    assert_eq!(default.status.code(), Some(1), "{default:?}");
    let default_rows: Vec<Value> = serde_json::from_slice(&default.stdout).unwrap();
    assert_eq!(
        default_rows
            .iter()
            .filter(|row| row["rule_number"] == 79)
            .count(),
        1
    );
    let reason = REASON_OUR_MIGRATION_TESTS_USE_THE_PROJECT_S;
    assert!(
        project
            .run("exempt", &["76", "--repository", "--reason", reason])
            .status
            .success()
    );
    assert_eq!(check(&project, 1)[0]["severity"], "review");
    let invalid = project.run(
        cli::EXEMPT,
        &[
            RULE_79,
            cli::FILE_FLAG,
            ORCHARD_CARGO_TOML,
            cli::REASON_FLAG,
            reason,
        ],
    );
    assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
    let saved = project.run(
        cli::EXEMPT,
        &[RULE_79, cli::REPOSITORY_FLAG, cli::REASON_FLAG, reason],
    );
    assert!(saved.status.success(), "{saved:?}");
    assert_eq!(check(&project, 0)[0]["exemption_reason"], reason);
    assert_eq!(
        project
            .run("check", &["--rule", "79", "--staged"])
            .status
            .code(),
        Some(2)
    );

    // Removing the SQLx dependency must deactivate the reminder.
    let manifest = project.read(cli::MANIFEST);
    project.revise(cli::MANIFEST, manifest.replace(PACKAGE_SQLX, PACKAGE_SERDE));
    assert!(check(&project, 0).is_empty());
    let root = project.path().to_owned();
    drop(project);
    assert!(!root.exists());
}
