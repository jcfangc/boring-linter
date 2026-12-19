mod test_support_for_cli;

use serde_json::Value;
use std::{fs, process::Command};
use test_support_for_cli::Fixture;

fn check(project: &Fixture, args: &[&str], status: i32) -> Vec<Value> {
    let result = project.run("check", &[args, &["--format", "json"]].concat());
    assert_eq!(result.status.code(), Some(status), "{result:?}");
    serde_json::from_slice(&result.stdout).unwrap()
}

fn sites(project: &Fixture, rules: &str, expected: &[(u64, &str)]) {
    let rows = check(project, &["--rule", rules], i32::from(!expected.is_empty()));
    let actual: Vec<_> = rows
        .iter()
        .map(|row| {
            (
                row["rule_number"].as_u64().unwrap(),
                row["path"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(actual, expected, "{rows:#?}");
}

#[test]
fn complete_mirror_is_discovered_by_cargo_and_by_the_linter() {
    let project = Fixture::from_project("wired-query-mutation-and-migrations");
    let output = Command::new("cargo")
        .current_dir(project.path())
        .env("CARGO_TARGET_DIR", project.path().join("target"))
        .args(["test", "--offline", "--tests", "--", "--list"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let listed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(listed.matches(": test").count(), 5, "{listed}");
    sites(&project, "61,62,63", &[]);
    let summary = project.run("check", &["--rule", "61,62,63"]);
    assert!(summary.status.success());
    let text = String::from_utf8(summary.stdout).unwrap();
    for number in 61..=63 {
        assert!(text.contains(&format!("[{number}]")), "{text}");
    }
    // Explicit selectors narrow the report, without hiding the supporting module chain.
    let rows = check(
        &project,
        &["--rule", "61", "src/databases/query/apples/find_by_id.rs"],
        0,
    );
    assert!(rows.is_empty());
}

#[test]
#[ignore = "requires rust-analyzer and rust-src"]
fn database_integration_tests_use_external_owners_under_default_check() {
    let project = Fixture::from_project("wired-query-mutation-and-migrations");
    let rows = check(&project, &[], 1);
    assert!(
        !rows
            .iter()
            .any(|r| matches!(r["rule_number"].as_u64(), Some(27 | 61..=63))),
        "{rows:?}"
    );
}

#[test]
fn every_file_including_the_reverse_migration_needs_a_separate_test() {
    let project = Fixture::from_project("full-suite-cannot-cover-individual-migrations");
    let rows = check(&project, &["--rule", "62,63"], 1);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0]["path"], "migrations/0002_add_weight.sql");
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains("tests_for_0002_add_weight.rs")
    );
    assert_eq!(rows[1]["path"], "migrations/0003_add_price.down.sql");
    assert!(
        rows[1]["cause"]
            .as_str()
            .unwrap()
            .contains("tests_for_0003_add_price_down.rs")
    );
    sites(&project, "63", &[]);
}

#[test]
fn file_exemption_does_not_cover_the_next_migration_or_the_suite() {
    let project = Fixture::from_project("full-suite-cannot-cover-individual-migrations");
    let owner = "migrations/0002_add_weight.sql";
    let reason = "The historical data fixture already checks this column.";
    let result = project.run("exempt", &["62", "--file", owner, "--reason", reason]);
    assert!(result.status.success(), "{result:?}");
    let rows = check(&project, &["--rule", "62", owner], 0);
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows[0]["exemption_reason"], reason);
    fs::remove_file(
        project
            .path()
            .join("tests/migrations/tests_for_all_migrations.rs"),
    )
    .unwrap();
    let rows = check(&project, &["--rule", "62,63"], 1);
    assert_eq!(rows.len(), 3, "{rows:#?}");
    assert_eq!(rows[1]["severity"], "review");
    assert_eq!(rows[2]["rule_number"], 63);
    assert_eq!(rows[2]["severity"], "review");
}

#[test]
fn comments_ignored_functions_and_unreachable_modules_do_not_count() {
    let project = Fixture::from_project("unwired-ignored-and-empty-tests");
    let rows = check(&project, &["--rule", "62,63"], 1);
    assert_eq!(rows.len(), 5, "{rows:?}");
    for index in [0, 1, 4] {
        assert!(
            rows[index]["cause"]
                .as_str()
                .unwrap()
                .contains("test declaration"),
            "{rows:?}"
        );
    }
    for index in [2, 3] {
        assert!(
            rows[index]["cause"]
                .as_str()
                .unwrap()
                .contains("module path"),
            "{rows:?}"
        );
    }
}

#[test]
fn orphaned_tests_do_not_satisfy_another_relation_signature() {
    let project = Fixture::from_project("mirror-path-and-orphan-on-rename");
    sites(
        &project,
        "61,62",
        &[
            (61, "src/databases/mutation/apples__purchases/buy.rs"),
            (61, "tests/databases/mutation/apples/tests_for_buy.rs"),
            (62, "tests/migrations/tests_for_0001_removed.rs"),
        ],
    );
    fs::remove_file(project.path().join("src/databases/query/apples/find.rs")).unwrap();
    let rows = check(
        &project,
        &[
            "--rule",
            "61",
            "tests/databases/query/apples/tests_for_find.rs",
        ],
        1,
    );
    assert_eq!(rows.len(), 1);
    assert!(rows[0]["cause"].as_str().unwrap().contains("Orphan"));
}

#[test]
fn cargo_target_must_be_enabled() {
    let project = Fixture::from_project("disabled-cargo-discovery");
    sites(
        &project,
        "62,63",
        &[
            (62, "migrations/0001_init.sql"),
            (63, "tests/migrations/tests_for_all_migrations.rs"),
        ],
    );
    let manifest = project.read("Cargo.toml");
    project.write(
        "Cargo.toml",
        format!("{manifest}\n[[test]]\nname = \"upgrade\"\npath = \"tests/migrations/main.rs\"\n"),
    );
    sites(&project, "62,63", &[]);
}

#[test]
fn staged_selection_never_substitutes_worktree_module_evidence() {
    let project = Fixture::from_project("disabled-cargo-discovery");
    let result = project.run("check", &["--staged", "--rule", "62", "--format", "json"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("without --staged"));
}

#[test]
fn same_version_in_another_package_is_not_a_match() {
    let project = Fixture::from_project("members-cannot-share-a-migration-test");
    sites(
        &project,
        "62,63",
        &[
            (63, "db-one/tests/migrations/tests_for_all_migrations.rs"),
            (62, "db-two/migrations/0001_init.sql"),
        ],
    );
}

#[test]
fn two_migration_names_must_not_share_one_test() {
    let project = Fixture::from_project("ambiguous-reversible-migration-name");
    let rows = check(&project, &["--rule", "62"], 1);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(
        rows.iter()
            .all(|row| row["cause"].as_str().unwrap().contains("Multiple sources"))
    );
}

#[test]
fn untracked_ignored_test_does_not_cover_an_operation() {
    let project = Fixture::from_project("wired-query-mutation-and-migrations");
    let name = "tests/databases/query/apples/tests_for_find_by_id.rs";
    project.write(".gitignore", format!("{name}\n"));
    sites(
        &project,
        "61",
        &[(61, "src/databases/query/apples/find_by_id.rs")],
    );
    assert!(
        Command::new("git")
            .current_dir(project.path())
            .args(["add", "-f", name])
            .status()
            .unwrap()
            .success()
    );
    sites(&project, "61", &[]);
}

#[test]
fn suite_exemption_is_independent_of_new_migration_files() {
    let project = Fixture::from_project("members-cannot-share-a-migration-test");
    let result = project.run(
        "exempt",
        &[
            "63",
            "--file",
            "db-one/tests/migrations/tests_for_all_migrations.rs",
            "--reason",
            "The workspace verifies complete upgrades centrally.",
        ],
    );
    assert!(result.status.success(), "{result:?}");
    project.write(
        "db-one/migrations/0002_expand.sql",
        "ALTER TABLE orders ADD COLUMN note text;",
    );
    let rows = check(
        &project,
        &["--rule", "62,63", "db-one/migrations/0002_expand.sql"],
        1,
    );
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0]["rule_number"], 62);
    assert_eq!(rows[0]["severity"], "review");
    assert_eq!(rows[1]["rule_number"], 63);
    assert_eq!(rows[1]["severity"], "exempt");
}
