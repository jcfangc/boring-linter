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

#[test]
fn detects_hidden_edits_without_modifying_git_index() {
    let fixture = project("detect-applied-migration-edits-hidden-by-index-flags");
    git(
        &fixture,
        &[
            "update-index",
            "--assume-unchanged",
            "migrations/002_create.sql",
        ],
    );
    git(
        &fixture,
        &[
            "update-index",
            "--skip-worktree",
            "migrations/010_index.sql",
        ],
    );
    let index = fs::read(fixture.0.join(".git/index")).unwrap();
    fixture.write("migrations/002_create.sql", "SELECT 2;\n");
    fixture.write("migrations/010_index.sql", "SELECT 3;\n");

    let output = check(&fixture, &[]);
    assert_eq!(fs::read(fixture.0.join(".git/index")).unwrap(), index);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert!(
        findings
            .iter()
            .all(|item| item["rule"] == "MIGRATION_IMMUTABLE")
    );
}

#[test]
fn accepts_unchanged_migration_with_index_flags() {
    let fixture = project("accept-byte-identical-applied-migrations-with-index-flags");
    git(
        &fixture,
        &[
            "update-index",
            "--assume-unchanged",
            "migrations/002_create.sql",
        ],
    );
    let output = check(&fixture, &[]);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
fn reports_checkout_line_ending_changes_even_when_git_normalizes_them() {
    let fixture = project("reject-applied-migration-line-ending-rewrite");
    fixture.write(".gitattributes", "migrations/*.sql text eol=crlf\n");
    fixture.write(
        "migrations/002_create.sql",
        "CREATE TABLE orders (id int);\r\n",
    );
    let output = check(&fixture, &[]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "MIGRATION_IMMUTABLE");
}

#[test]
fn detects_forward_migration_version_collision_in_both_git_views() {
    let fixture = project("reject-sqlx-duplicate-numeric-forward-versions");
    fixture.write("migrations/011_first.up.sql", "SELECT 1;");
    fixture.write("migrations/11_second.sql", "SELECT 2;");
    fixture.write("migrations/011_first.down.sql", "SELECT 3;");
    git(&fixture, &["add", "migrations"]);

    for remove_worktree_file in [false, true] {
        if remove_worktree_file {
            fs::remove_file(fixture.0.join("migrations/11_second.sql")).unwrap();
        }
        let output = check(&fixture, &["--sqlx-order"]);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0]["rule"], "SQLX_MIGRATION_VERSION_COLLISION");
        let cause = findings[0]["cause"].as_str().unwrap();
        assert!(cause.contains("011_first.up.sql") && cause.contains("11_second.sql"));
    }
}

#[test]
fn keeps_one_forward_and_rollback_file_per_version() {
    let fixture = project("accept-reversible-sqlx-pair-without-duplicate-rollback");
    fixture.write("migrations/011_change.up.sql", "SELECT 1;");
    fixture.write("migrations/011_change.down.sql", "SELECT 2;");
    let output = check(&fixture, &["--sqlx-order"]);
    assert!(output.status.success(), "{output:?}");

    fixture.write("migrations/11_other.down.sql", "SELECT 3;");
    let output = check(&fixture, &["--sqlx-order"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "SQLX_MIGRATION_VERSION_COLLISION");
    assert!(findings[0]["cause"].as_str().unwrap().contains("rollback"));
}

#[test]
fn does_not_merge_staged_only_and_worktree_only_migration_versions() {
    let fixture = project("separate-sqlx-stage-and-worktree-version-views");
    fixture.write("migrations/011_staged.sql", "SELECT 1;");
    git(&fixture, &["add", "migrations/011_staged.sql"]);
    fs::remove_file(fixture.0.join("migrations/011_staged.sql")).unwrap();
    fixture.write("migrations/11_worktree.sql", "SELECT 2;");
    git(&fixture, &["add", "-N", "migrations/11_worktree.sql"]);

    let output = check(&fixture, &["--sqlx-order"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"[]\n");
}

#[cfg(unix)]
#[test]
fn follows_a_worktree_migration_symlink_for_version_collisions() {
    let fixture = project("sqlx-reads-symlinked-migration-file");
    fixture.write("migration-source.txt", "SELECT 1;");
    fixture.write("migrations/011_regular.sql", "SELECT 2;");
    std::os::unix::fs::symlink(
        "../migration-source.txt",
        fixture.0.join("migrations/11_link.sql"),
    )
    .unwrap();
    let output = check(&fixture, &["--sqlx-order"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "SQLX_MIGRATION_VERSION_COLLISION");
}

#[test]
fn gitlinks_with_migration_like_names_are_not_staged_sql_files() {
    let fixture = project("ignore-staged-gitlink-named-like-a-migration");
    let commit = Command::new("git")
        .current_dir(&fixture.0)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    assert!(commit.status.success(), "{commit:?}");
    let commit = String::from_utf8(commit.stdout).unwrap();
    git(
        &fixture,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{},migrations/11_submodule.sql", commit.trim()),
        ],
    );
    fs::create_dir(fixture.0.join("migrations/11_submodule.sql")).unwrap();
    fixture.write("migrations/011_regular.sql", "SELECT 2;");
    git(&fixture, &["add", "migrations/011_regular.sql"]);

    let output = check(&fixture, &["--sqlx-order"]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"[]\n");
}
