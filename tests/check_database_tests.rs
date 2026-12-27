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

fn listed_tests(project: &Fixture, options: &[&str]) -> String {
    let output = Command::new("cargo")
        .current_dir(project.path())
        .env("CARGO_TARGET_DIR", project.path().join("target"))
        .args(["test", "--offline", "--tests"])
        .args(options)
        .args(["--", "--list"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn complete_mirror_is_discovered_by_cargo_and_by_the_linter() {
    let project = Fixture::from_project("wired-query-mutation-and-migrations");
    let listed = listed_tests(&project, &[]);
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
const TARGET_CONDITIONS: &str = "cargo-target-and-attribute-conditions";
const OPERATIONS: &str = "sql-and-rust-operations";
const OPERATION: &str = "src/databases/query/apples/find.rs";
const FIND_SQL: &str = "src/databases/query/apples/find.SQL";
const FIND_TEST: &str = "tests/databases/query/apples/tests_for_find.rs";
const RESTOCK_SQL: &str = "databases/mutation/apples/restock.sql";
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
    let listed = listed_tests(&project, &["--features", "upgrades"]);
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
fn cargo_required_features_make_the_entire_migration_target_conditional() {
    let project = Fixture::from_project(TARGET_CONDITIONS);
    let default = listed_tests(&project, &[]);
    let enabled = listed_tests(&project, &["--features", "upgrades"]);
    for test in ["apples_have_a_key", "schema_includes_prices"] {
        assert!(!default.contains(test), "{default}");
        assert!(enabled.contains(test), "{enabled}");
    }

    sites(&project, "62,63", &[(62, INITIAL), (63, SUITE)]);
    exempt(&project, "62", INITIAL);
    exempt(&project, "63", SUITE);
    let rows = check(&project, &["--rule", "62,63"], 0);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row["severity"] == "exempt"));

    project.write(SUITE, format!("#[ignore]\n{}", project.read(SUITE)));
    let rows = check(&project, &["--rule", "63"], 1);
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains("Cannot be exempted")
    );
    reject(&project, &["63", "--file", SUITE]);
}

#[test]
fn constant_cfg_and_lint_attributes_preserve_the_active_operation_test() {
    let project = Fixture::from_project(TARGET_CONDITIONS);
    let listed = listed_tests(&project, &[]);
    assert!(listed.contains("lookup_binds_the_id: test"), "{listed}");
    sites(&project, "61", &[]);

    let path = "tests/databases/query/apples/tests_for_find.rs";
    let source = project.read(path);
    for guard in [
        "#[cfg(false)]",
        "#[cfg_attr(true, ignore)]",
        "#[cfg_attr(test, cfg(false))]",
        "#[cfg_attr(test, allow(dead_code), cfg_attr(test, ignore))]",
    ] {
        project.write(
            path,
            source.replace("#[test]", &format!("{guard}\n#[test]")),
        );
        sites(&project, "61", &[(61, OPERATION)]);
        reject(&project, &["61", "--file", OPERATION]);
    }
}

#[test]
fn custom_test_binaries_do_not_prove_builtin_test_discovery() {
    let project = Fixture::from_project("custom-harness-skips-default-tests");
    let operation = "src/databases/query/accounts/find.rs";
    let name = "rejects_an_invalid_account_id: test";
    assert!(!listed_tests(&project, &[]).contains(name));
    sites(&project, "61", &[(61, operation)]);
    reject(&project, &["61", "--file", operation]);

    let manifest = project.read("Cargo.toml");
    project.write(
        "Cargo.toml",
        manifest.replace("harness = false", "harness = true"),
    );
    assert!(listed_tests(&project, &[]).contains(name));
    sites(&project, "61", &[]);
}

#[test]
fn conditional_test_attributes_distinguish_an_unknown_guard_from_a_disabled_test() {
    let project = Fixture::from_project(TARGET_CONDITIONS);
    let path = "tests/databases/query/apples/tests_for_find.rs";
    let source = project.read(path);
    let guard = r#"#[cfg_attr(not(feature = "upgrades"), cfg(false))]"#;
    project.write(
        path,
        source.replace("#[test]", &format!("{guard}\n#[test]")),
    );
    let name = "lookup_binds_the_id: test";
    assert!(!listed_tests(&project, &[]).contains(name));
    assert!(listed_tests(&project, &["--features", "upgrades"]).contains(name));
    sites(&project, "61", &[(61, OPERATION)]);
    exempt(&project, "61", OPERATION);
    let rows = check(&project, &["--rule", "61"], 0);
    assert_eq!(rows[0]["severity"], "exempt");

    let guard = r#"#[cfg_attr(not(feature = "upgrades"), ignore)]"#;
    project.write(
        path,
        source.replace("#[test]", &format!("{guard}\n#[test]")),
    );
    assert_eq!(
        check(&project, &["--rule", "61"], 0)[0]["severity"],
        "exempt"
    );
    project.write(
        path,
        source.replace("#[test]", "#[cfg_attr(test, ignore)]\n#[test]"),
    );
    reject(&project, &["61", "--file", OPERATION]);
}

#[test]
fn sql_only_and_rust_only_operations_each_need_a_cargo_test() {
    let project = Fixture::from_project(OPERATIONS);
    let listed = listed_tests(&project, &[]);
    assert_eq!(listed.matches(": test").count(), 3, "{listed}");
    sites(&project, "61,62,63", &[]);

    project.write(".gitignore", "tests/databases/\n");
    project.write("src/databases/query/apples/mod.SQL", "SELECT 1;");
    project.write("src/databases/query/apples/mod.rs", "");
    project.write("src/databases/query/apples/helper.py", "");
    sites(
        &project,
        "61,62,63",
        &[
            (61, RESTOCK_SQL),
            (61, "src/databases/mutation/apples/buy.rs"),
            (61, FIND_SQL),
        ],
    );
    let selected = check(&project, &["--rule", "61", FIND_SQL], 1);
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0]["path"], FIND_SQL);
    assert!(selected[0]["cause"].as_str().unwrap().contains(FIND_TEST));
    let mut default = check(&project, &[FIND_SQL], 1);
    default.retain(|row| row["rule_number"] == 61);
    assert_eq!(default, selected);
    reject(&project, &["61", "--file", FIND_SQL]);
}

#[test]
fn a_companion_preserves_the_mirror_until_the_last_source_disappears() {
    let project = Fixture::from_project(OPERATIONS);
    project.write(
        OPERATION,
        "pub const FIND: &str = include_str!(\"find.SQL\");",
    );
    sites(&project, "61", &[]);
    fs::remove_file(project.path().join(OPERATION)).unwrap();
    assert!(check(&project, &["--rule", "61", FIND_TEST], 0).is_empty());
    fs::remove_file(project.path().join(FIND_SQL)).unwrap();
    let rows = check(&project, &["--rule", "61", FIND_TEST], 1);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["path"], FIND_TEST);
    assert!(rows[0]["cause"].as_str().unwrap().contains("Orphan"));
}

#[test]
fn file_exemptions_follow_the_current_operation_owner() {
    let project = Fixture::from_project(OPERATIONS);
    project.write(
        FIND_TEST,
        format!(
            "#[cfg(feature = \"upgrades\")]\n{}",
            project.read(FIND_TEST)
        ),
    );
    sites(&project, "61", &[(61, FIND_SQL)]);
    exempt(&project, "61", FIND_SQL);
    assert_eq!(
        check(&project, &["--rule", "61"], 0)[0]["severity"],
        "exempt"
    );

    project.write(
        OPERATION,
        "pub const FIND: &str = include_str!(\"find.SQL\");",
    );
    let rows = check(
        &project,
        &["--rule", "61", FIND_SQL, OPERATION, FIND_TEST],
        1,
    );
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["path"], OPERATION);
    assert_eq!(rows[0]["severity"], "review");
    reject(&project, &["61", "--file", FIND_SQL]);
    exempt(&project, "61", OPERATION);
    assert_eq!(
        check(&project, &["--rule", "61", FIND_SQL], 0)[0]["severity"],
        "exempt"
    );
}

#[test]
fn two_operation_roots_cannot_share_the_same_test() {
    let project = Fixture::from_project(OPERATIONS);
    let rust = "src/databases/mutation/apples/restock.rs";
    let companion = "src/databases/mutation/apples/restock.SQL";
    let test = "tests/databases/mutation/apples/tests_for_restock.rs";
    project.write(
        rust,
        "pub const RESTOCK: &str = include_str!(\"restock.SQL\");",
    );
    project.write(companion, project.read(RESTOCK_SQL));
    let rows = check(&project, &["--rule", "61"], 1);
    assert_eq!(rows.len(), 2, "{rows:#?}");
    assert_eq!(rows[0]["path"], RESTOCK_SQL);
    assert_eq!(rows[1]["path"], rust);
    assert!(
        rows.iter()
            .all(|row| row["cause"].as_str().unwrap().contains("Multiple sources"))
    );
    assert_eq!(check(&project, &["--rule", "61", test], 1), rows);
    assert_eq!(
        check(&project, &["--rule", "61", RESTOCK_SQL], 1),
        rows[..1]
    );
    assert_eq!(check(&project, &["--rule", "61", companion], 1), rows[1..]);
    reject(&project, &["61", "--file", RESTOCK_SQL]);
}

#[test]
fn a_member_named_src_owns_its_own_sql_operations() {
    let project = Fixture::from_project(OPERATIONS);
    project.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"src\"]\nresolver = \"3\"\n",
    );
    project.write(
        "src/Cargo.toml",
        "[package]\nname = \"orchard\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[lib]\npath = \"lib.rs\"\n",
    );
    let rows = check(&project, &["--rule", "61", FIND_SQL], 1);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0]["path"], FIND_SQL);
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains(&format!("src/{FIND_TEST}"))
    );
}

#[test]
fn selecting_an_uppercase_sql_file_also_checks_the_matching_operation() {
    let project = Fixture::from_project(TARGET_CONDITIONS);
    fs::remove_file(project.path().join(FIND_TEST)).unwrap();
    let selected = check(&project, &["--rule", "61", FIND_SQL], 1);
    assert_eq!(selected, check(&project, &["--rule", "61", OPERATION], 1));
    assert_eq!(selected[0]["path"], OPERATION);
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
fn a_member_migration_directory_requires_a_suite_before_the_first_sql_file() {
    let project = Fixture::from_project("member-migration-directory-without-sql");
    sites(
        &project,
        "61,62,63",
        &[(63, "orchard/tests/migrations/tests_for_all_migrations.rs")],
    );
    let rows = check(&project, &["--rule", "63", "orchard/src/lib.rs"], 0);
    assert!(rows.is_empty());
    sites(&project, "61,62", &[]);

    fs::rename(
        project.path().join("orchard/migrations"),
        project.path().join("orchard/docs"),
    )
    .unwrap();
    sites(&project, "63", &[]);
    // A checkout without database evidence should still work when a member is unavailable.
    project.write("Cargo.toml", "[workspace]\nmembers = [\"missing\"]\n");
    sites(&project, "63", &[]);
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
