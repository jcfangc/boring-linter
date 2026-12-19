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

const CONDITIONAL: &str = "conditional-tests-need-file-evidence";
const OPERATION: &str = "src/databases/query/apples/find.rs";
const INITIAL: &str = "migrations/0001_init.sql";
const WEIGHT: &str = "migrations/0002_weight.sql";
const SUITE: &str = "tests/migrations/tests_for_all_migrations.rs";
const REASON: &str = "Cargo lists this test with the upgrades feature enabled.";

fn reject(project: &Fixture, args: &[&str]) {
    let lock = project.path().join("boring.lock");
    let before = fs::read(&lock).ok();
    let output = project.run("exempt", &[args, &["--reason", REASON]].concat());
    assert_eq!(output.status.code(), Some(2), "{args:?} {output:?}");
    assert_eq!(fs::read(lock).ok(), before);
}

fn exempt(project: &Fixture, rule: &str, path: &str) {
    let output = project.run("exempt", &[rule, "--file", path, "--reason", REASON]);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn missing_or_ambiguous_tests_and_orphans_cannot_be_exempted() {
    for (name, rule, path) in [
        (
            "mirror-path-and-orphan-on-rename",
            "61",
            "src/databases/mutation/apples__purchases/buy.rs",
        ),
        (
            "mirror-path-and-orphan-on-rename",
            "61",
            "tests/databases/mutation/apples/tests_for_buy.rs",
        ),
        (
            "mirror-path-and-orphan-on-rename",
            "62",
            "tests/migrations/tests_for_0001_removed.rs",
        ),
        (
            "full-suite-cannot-cover-individual-migrations",
            "62",
            "migrations/0002_add_weight.sql",
        ),
        (
            "members-cannot-share-a-migration-test",
            "63",
            "db-one/tests/migrations/tests_for_all_migrations.rs",
        ),
        (
            "ambiguous-reversible-migration-name",
            "62",
            "migrations/0002_add_price.up.sql",
        ),
        ("disabled-cargo-discovery", "62", INITIAL),
    ] {
        let project = Fixture::from_project(name);
        reject(&project, &[rule, "--file", path]);
    }
}

#[test]
fn file_exemptions_only_cover_the_selected_unverified_connection() {
    let project = Fixture::from_project(CONDITIONAL);
    let output = Command::new("cargo")
        .current_dir(project.path())
        .env("CARGO_TARGET_DIR", project.path().join("target"))
        .args([
            "test",
            "--offline",
            "--tests",
            "--features",
            "upgrades",
            "--",
            "--list",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let listed = String::from_utf8(output.stdout).unwrap();
    assert_eq!(listed.matches(": test").count(), 4, "{listed}");

    let rows = check(&project, &["--rule", "61,62,63"], 1);
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert!(
        rows.iter()
            .all(|row| row["cause"].as_str().unwrap().contains("--file"))
    );
    reject(
        &project,
        &["62", "--file", "tests/migrations/tests_for_0001_init.rs"],
    );
    reject(
        &project,
        &["62", "--file", INITIAL, "--fingerprint", &"0".repeat(64)],
    );
    exempt(&project, "62", INITIAL);
    let rows = check(&project, &["--rule", "62", INITIAL], 0);
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows[0]["exemption_reason"], REASON);
    let rows = check(&project, &["--rule", "62,63"], 1);
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!(rows[1]["severity"], "review");
    assert_eq!(rows[2]["severity"], "review");
    for (rule, file) in [("61", OPERATION), ("62", WEIGHT), ("63", SUITE)] {
        exempt(&project, rule, file);
    }
    let rows = check(&project, &["--rule", "61,62,63"], 0);
    assert_eq!(rows.len(), 4);
    assert!(rows.iter().all(|row| row["severity"] == "exempt"));
}

#[test]
fn comments_ignored_functions_and_unreachable_modules_do_not_count() {
    let project = Fixture::from_project("unwired-ignored-and-empty-tests");
    let rows = check(&project, &["--rule", "62,63"], 1);
    assert_eq!(rows.len(), 5, "{rows:?}");
    for row in &rows {
        reject(
            &project,
            &[
                &row["rule_number"].to_string(),
                "--file",
                row["path"].as_str().unwrap(),
            ],
        );
    }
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
fn existing_exemptions_cannot_cover_missing_ignored_or_disconnected_tests() {
    let project = Fixture::from_project(CONDITIONAL);
    for (rule, file) in [
        ("61", OPERATION),
        ("62", INITIAL),
        ("62", WEIGHT),
        ("63", SUITE),
    ] {
        exempt(&project, rule, file);
    }
    fs::remove_file(
        project
            .path()
            .join("tests/databases/query/apples/tests_for_find.rs"),
    )
    .unwrap();
    project.write(
        "tests/migrations/tests_for_0001_init.rs",
        "#[test] #[ignore] fn ignored() {}",
    );
    project.write(
        "tests/migrations/tests_for_0002_weight.rs",
        "// #[test] fn only_a_comment() {}",
    );
    project.write(
        "tests/migrations/main.rs",
        project
            .read("tests/migrations/main.rs")
            .replace("mod tests_for_all_migrations;", ""),
    );
    let rows = check(&project, &["--rule", "61,62,63"], 1);
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert!(
        rows.iter()
            .all(|r| r["severity"] == "review" && r["exemption_reason"].is_null())
    );
    for row in rows {
        assert!(
            row["cause"]
                .as_str()
                .unwrap()
                .contains("Cannot be exempted")
        );
        reject(
            &project,
            &[
                &row["rule_number"].to_string(),
                "--file",
                row["path"].as_str().unwrap(),
            ],
        );
    }
}

#[test]
fn database_test_rules_require_file_scope_and_reject_old_locks() {
    let project = Fixture::from_project(CONDITIONAL);
    for number in ["61", "62", "63"] {
        reject(&project, &[number, "--repository"]);
        reject(&project, &[number, "--directory", "migrations"]);
    }
    // Use fingerprints emitted by the previous source-scoped implementation.
    project.write("boring.lock", project.read("previous-lock.json"));
    let rows = check(&project, &["--rule", "62"], 1);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row["severity"] == "review"));
    exempt(&project, "62", INITIAL);
    let rows = check(&project, &["--rule", "62"], 1);
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows[1]["severity"], "review");
}

#[test]
fn catalog_only_offers_database_test_fingerprints_for_files() {
    let project = Fixture::from_project(CONDITIONAL);
    let catalog = |args: &[&str]| {
        let output = project.run("rules", &[args, &["--format", "json"]].concat());
        assert!(output.status.success(), "{output:?}");
        let rules: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        rules
            .into_iter()
            .filter(|r| matches!(r["number"].as_u64(), Some(61..=63)))
            .collect::<Vec<_>>()
    };
    assert!(catalog(&["--repository"]).is_empty());
    assert!(catalog(&["--directory", "migrations"]).is_empty());
    let all = catalog(&[]);
    assert_eq!(all.len(), 3);
    assert!(
        all.iter()
            .all(|r| r["policy"] == "file_only" && r["fingerprint"].is_null())
    );
    let files = catalog(&["--file", INITIAL]);
    assert_eq!(files.len(), 3);
    let fingerprint = files[1]["fingerprint"].as_str().unwrap();
    let result = project.run(
        "exempt",
        &[
            "62",
            "--file",
            INITIAL,
            "--reason",
            REASON,
            "--fingerprint",
            fingerprint,
        ],
    );
    assert!(result.status.success(), "{result:?}");
}
