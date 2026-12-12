mod lab_for_cli;

use std::fs;
use std::process::{Command, Output};

use lab_for_cli::Fixture;
use serde_json::Value;

fn git(fixture: &Fixture, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(&fixture.0)
        .args([
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.test",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
}

fn project(name: &str) -> Fixture {
    let fixture = Fixture::new(name);
    fs::create_dir(fixture.0.join("migrations")).unwrap();
    fixture.write(
        "migrations/002_create.sql",
        "CREATE TABLE orders (id int);\n",
    );
    fixture.write(
        "migrations/010_index.sql",
        "CREATE INDEX lookup ON orders (id);\n",
    );
    git(&fixture, &["add", "migrations"]);
    git(
        &fixture,
        &["commit", "--no-gpg-sign", "-qm", "Applied migrations"],
    );
    git(&fixture, &["tag", "applied"]);
    fixture
}

fn check(fixture: &Fixture, extra: &[&str]) -> Output {
    fixture.run(
        "check-migrations",
        &[
            &[
                "--baseline",
                "applied",
                "--directory",
                "migrations",
                "--format",
                "json",
            ][..],
            extra,
        ]
        .concat(),
    )
}

#[test]
fn applied_migrations_include_staged_only_edits_and_worktree_deletions() {
    let fixture = project("reject-applied-migration-edits-and-deletions");
    fixture.write("migrations/002_create.sql", "SELECT 1;\n");
    git(&fixture, &["add", "migrations/002_create.sql"]);
    fixture.write(
        "migrations/002_create.sql",
        "CREATE TABLE orders (id int);\n",
    );
    fs::rename(
        fixture.0.join("migrations/010_index.sql"),
        fixture.0.join("migrations/011_index.sql"),
    )
    .unwrap();

    let output = check(&fixture, &[]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    for (item, name) in findings.iter().zip(["002_create.sql", "010_index.sql"]) {
        assert_eq!(item["rule"], "MIGRATION_IMMUTABLE");
        assert!(item["path"].as_str().unwrap().ends_with(name));
    }
    assert_eq!(findings.len(), 2);
}

#[test]
fn new_sqlx_migrations_must_follow_the_baseline_numerically() {
    let fixture = project("reject-sqlx-migrations-inserted-before-applied-versions");
    fixture.write("migrations/9_late.up.sql", "SELECT 1;\n");
    fixture.write("migrations/011_append.sql", "SELECT 2;\n");
    let output = check(&fixture, &["--sqlx-order"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "SQLX_MIGRATION_ORDER");
    assert!(
        findings[0]["path"]
            .as_str()
            .unwrap()
            .ends_with("9_late.up.sql")
    );
}

#[test]
fn appending_migrations_leaves_an_applied_project_clean() {
    let fixture = project("allow-appending-sqlx-migrations-after-baseline");
    fixture.write("migrations/011_append.sql", "SELECT 1;\n");
    let output = check(&fixture, &["--sqlx-order"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
fn an_unknown_baseline_is_an_execution_error() {
    let fixture = project("fail-when-applied-migration-baseline-is-unknown");
    let output = fixture.run(
        "check-migrations",
        &[
            "--baseline",
            "unknown",
            "--directory",
            "migrations",
            "--format",
            "json",
        ],
    );
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}
