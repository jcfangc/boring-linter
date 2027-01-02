// boring:reason[110] These paired positive and negative layouts use the same fixture and expected site table to distinguish migration and operation ownership.
pub mod cli;

use cli::Fixture;
use serde_json::Value;
use std::{fs, process::Command};

const APPLES_HAVE_A_KEY: &str = "apples_have_a_key";
const CASE_AMBIGUOUS_REVERSIBLE_MIGRATION_NAME: &str = "ambiguous-reversible-migration-name";
const CASE_CUSTOM_HARNESS_SKIPS_DEFAULT_TESTS: &str = "custom-harness-skips-default-tests";
const CASE_DISABLED_CARGO_DISCOVERY: &str = "disabled-cargo-discovery";
const CASE_FULL_SUITE_CANNOT_COVER_INDIVIDUAL_MIGRATIONS: &str =
    "full-suite-cannot-cover-individual-migrations";
const CASE_MEMBERS_CANNOT_SHARE_A_MIGRATION_TEST: &str = "members-cannot-share-a-migration-test";
const CASE_MEMBER_MIGRATION_DIRECTORY_WITHOUT_SQL: &str = "member-migration-directory-without-sql";
const CASE_MIRROR_PATH_AND_ORPHAN_ON_RENAME: &str = "mirror-path-and-orphan-on-rename";
const CASE_UNWIRED_IGNORED_AND_EMPTY_TESTS: &str = "unwired-ignored-and-empty-tests";
const CASE_WIRED_QUERY_MUTATION_AND_MIGRATIONS: &str = "wired-query-mutation-and-migrations";
const CFG_ATTR_NOT_FEATURE_UPGRADES_IGNORE: &str =
    r#"#[cfg_attr(not(feature = "upgrades"), ignore)]"#;
const CFG_ATTR_TEST_ALLOW_DEAD_CODE_CFG: &str =
    "#[cfg_attr(test, allow(dead_code), cfg_attr(test, ignore))]";
const COMMENTED_TEST: &str = "// #[test] fn only_a_comment() {}";
const CONDITIONALLY_IGNORED_TEST: &str = "#[cfg_attr(test, ignore)]\n#[test]";
const CONDITIONAL_UPGRADE_TEST: &str = r#"#[cfg_attr(not(feature = "upgrades"), cfg(false))]"#;
const DB_ONE_TESTS_MIGRATIONS_TESTS_FOR_ALL_MIGRATIONS_RS: &str =
    "db-one/tests/migrations/tests_for_all_migrations.rs";
const DB_TWO_MIGRATIONS_0001_INIT_SQL: &str = "db-two/migrations/0001_init.sql";
const DISABLED_CFG: &str = "#[cfg(false)]";
const DISABLED_IN_TESTS: &str = "#[cfg_attr(test, cfg(false))]";
const EMPTY: &str = "";
const HARNESS_FALSE: &str = "harness = false";
const HARNESS_TRUE: &str = "harness = true";
const IGNORED_CFG: &str = "#[cfg_attr(true, ignore)]";
const LOOKUP_BINDS_THE_ID_TEST: &str = "lookup_binds_the_id: test";
const MIGRATIONS: &str = "migrations";
const MIGRATIONS_0002_ADD_PRICE_UP_SQL: &str = "migrations/0002_add_price.up.sql";
const MIGRATIONS_0002_ADD_WEIGHT_SQL: &str = "migrations/0002_add_weight.sql";
const MOD_TESTS_FOR_ALL_MIGRATIONS: &str = "mod tests_for_all_migrations;";
const ORCHARD_DOCS: &str = "orchard/docs";
const ORCHARD_MIGRATIONS: &str = "orchard/migrations";
const ORCHARD_SRC_LIB_RS: &str = "orchard/src/lib.rs";
const ORCHARD_TESTS_MIGRATIONS_TESTS_FOR_ALL_MIGRATIONS_RS: &str =
    "orchard/tests/migrations/tests_for_all_migrations.rs";
const PACKAGE_MANIFEST: &str = "[package]\nname = \"orchard\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[lib]\npath = \"lib.rs\"\n";
const PREVIOUS_LOCK_JSON: &str = "previous-lock.json";
const PUB_CONST_FIND_STR_INCLUDE_STR_FIND_SQL: &str =
    "pub const FIND: &str = include_str!(\"find.SQL\");";
const PUB_CONST_RESTOCK_STR_INCLUDE_STR_RESTOCK_SQL: &str =
    "pub const RESTOCK: &str = include_str!(\"restock.SQL\");";
const REJECTS_AN_INVALID_ACCOUNT_ID_TEST: &str = "rejects_an_invalid_account_id: test";
const RULES_61_62: &str = "61,62";
const RULES_61_62_63: &str = "61,62,63";
const RULES_62_63: &str = "62,63";
const RULE_61: &str = "61";
const RULE_62: &str = "62";
const RULE_63: &str = "63";
const SCHEMA_INCLUDES_PRICES: &str = "schema_includes_prices";
const SELECT_1: &str = "SELECT 1;";
const SRC_CARGO_TOML: &str = "src/Cargo.toml";
const SRC_DATABASES_MUTATION_APPLES_BUY_RS: &str = "src/databases/mutation/apples/buy.rs";
const SRC_DATABASES_MUTATION_APPLES_PURCHASES_BUY_RS: &str =
    "src/databases/mutation/apples__purchases/buy.rs";
const SRC_DATABASES_MUTATION_APPLES_RESTOCK_RS: &str = "src/databases/mutation/apples/restock.rs";
const SRC_DATABASES_MUTATION_APPLES_RESTOCK_SQL: &str = "src/databases/mutation/apples/restock.SQL";
const SRC_DATABASES_QUERY_ACCOUNTS_FIND_RS: &str = "src/databases/query/accounts/find.rs";
const SRC_DATABASES_QUERY_APPLES_FIND_BY_ID_RS: &str = "src/databases/query/apples/find_by_id.rs";
const SRC_DATABASES_QUERY_APPLES_HELPER_PY: &str = "src/databases/query/apples/helper.py";
const SRC_DATABASES_QUERY_APPLES_MOD_RS: &str = "src/databases/query/apples/mod.rs";
const SRC_DATABASES_QUERY_APPLES_MOD_SQL: &str = "src/databases/query/apples/mod.SQL";
const TEST: &str = "test";
const TESTS_DATABASES: &str = "tests/databases/\n";
const TESTS_DATABASES_MUTATION_APPLES_TESTS_FOR_BUY_RS: &str =
    "tests/databases/mutation/apples/tests_for_buy.rs";
const TESTS_DATABASES_MUTATION_APPLES_TESTS_FOR_RESTOCK_RS: &str =
    "tests/databases/mutation/apples/tests_for_restock.rs";
const TESTS_DATABASES_QUERY_APPLES_TESTS_FOR_FIND_BY_ID_RS: &str =
    "tests/databases/query/apples/tests_for_find_by_id.rs";
const TESTS_MIGRATIONS_MAIN_RS: &str = "tests/migrations/main.rs";
const TESTS_MIGRATIONS_TESTS_FOR_0001_INIT_RS: &str = "tests/migrations/tests_for_0001_init.rs";
const TESTS_MIGRATIONS_TESTS_FOR_0001_REMOVED_RS: &str =
    "tests/migrations/tests_for_0001_removed.rs";
const TESTS_MIGRATIONS_TESTS_FOR_0002_WEIGHT_RS: &str = "tests/migrations/tests_for_0002_weight.rs";
const TEST_ATTRIBUTE: &str = "#[test]";
const TEST_IGNORE_FN_IGNORED: &str = "#[test] #[ignore] fn ignored() {}";
const UPGRADES: &str = "upgrades";
const WORKSPACE_MEMBERS_MISSING: &str = "[workspace]\nmembers = [\"missing\"]\n";
const WORKSPACE_MEMBERS_SRC_RESOLVER_3: &str =
    "[workspace]\nmembers = [\"src\"]\nresolver = \"3\"\n";
const ZERO_DIGIT: &str = "0";

// Compare diagnostics by both file and rule so two obligations cannot trade locations.
#[derive(Debug, PartialEq, Clone, Copy)]
struct Site<'a> {
    rule: u64,
    path: &'a str,
}

fn sites(project: &Fixture, rules: &str, expected: &[Site<'_>]) {
    let rows = project.check_json(&[cli::RULE_FLAG, rules], i32::from(!expected.is_empty()));
    let actual = rows.iter().map(|row| Site {
        rule: row[cli::RULE_NUMBER_KEY].as_u64().unwrap(),
        path: row[cli::PATH_KEY].as_str().unwrap(),
    });
    assert!(
        actual.eq(expected.iter().copied()),
        "expected {expected:?}, received {rows:#?}"
    );
}

// A missing test has no reviewable connection, even with an explicit reason.
struct RejectedCase {
    name: &'static str,
    rule: &'static str,
    path: &'static str,
}
// Each conditional connection belongs to one source file and one test obligation.
struct FileReview {
    rule: &'static str,
    file: &'static str,
}

fn listed_tests(project: &Fixture, options: &[&str]) -> String {
    let output = Command::new(cli::CARGO)
        .current_dir(project.path())
        .env(cli::CARGO_TARGET_ENV, project.path().join(cli::BUILD_DIR))
        .args([TEST, cli::OFFLINE_FLAG, cli::TESTS_FLAG])
        .args(options)
        .args([cli::END_OPTIONS, cli::LIST_FLAG])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn complete_mirror_is_discovered_by_cargo_and_by_the_linter() {
    let project = Fixture::from_project(CASE_WIRED_QUERY_MUTATION_AND_MIGRATIONS);
    let listed = listed_tests(&project, &[]);
    assert_eq!(listed.matches(": test").count(), 5, "{listed}");
    sites(&project, RULES_61_62_63, &[]);
    let summary = project.run(cli::CHECK, &[cli::RULE_FLAG, RULES_61_62_63]);
    assert!(summary.status.success());
    let text = String::from_utf8(summary.stdout).unwrap();
    // Report all three obligations even when every test exists.
    for number in [RULE_61, RULE_62, RULE_63] {
        // Check the per-rule summary even when no individual diagnostic is emitted.
        assert!(text.contains(&format!("[{number}]")), "{text}");
    }
    // Explicit selectors narrow the report, without hiding the supporting module chain.
    let rows = project.check_json(
        &[
            cli::RULE_FLAG,
            RULE_61,
            SRC_DATABASES_QUERY_APPLES_FIND_BY_ID_RS,
        ],
        cli::SUCCESS,
    );
    assert!(rows.is_empty());
}

#[test]
#[ignore = "requires rust-analyzer and rust-src"]
fn database_integration_tests_use_external_owners_under_default_check() {
    let project = Fixture::from_project(CASE_WIRED_QUERY_MUTATION_AND_MIGRATIONS);
    let rows = project.check_json(&[], cli::FINDINGS);
    assert!(
        !rows
            .iter()
            .any(|r| matches!(r["rule_number"].as_u64(), Some(27 | 61..=63))),
        "{rows:?}"
    );
}

#[test]
fn every_file_including_the_reverse_migration_needs_a_separate_test() {
    let project = Fixture::from_project(CASE_FULL_SUITE_CANNOT_COVER_INDIVIDUAL_MIGRATIONS);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_62_63], cli::FINDINGS);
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
    sites(&project, RULE_63, &[]);
}

const CONDITIONAL: &str = "conditional-tests-need-file-evidence";
const TARGET_CONDITIONS: &str = "cargo-target-and-attribute-conditions";
const OPERATIONS: &str = "sql-and-rust-operations";
const MIGRATION_TEST_RULE: u16 = 62;
const OPERATION_TEST_RULE: u64 = 61;
const SHA256_HEX_LENGTH: usize = 64;
const OPERATION: &str = "src/databases/query/apples/find.rs";
const FIND_SQL: &str = "src/databases/query/apples/find.SQL";
const FIND_TEST: &str = "tests/databases/query/apples/tests_for_find.rs";
const RESTOCK_SQL: &str = "databases/mutation/apples/restock.sql";
const INITIAL: &str = "migrations/0001_init.sql";
const WEIGHT: &str = "migrations/0002_weight.sql";
const SUITE: &str = "tests/migrations/tests_for_all_migrations.rs";
const REASON: &str = "Cargo lists this test with the upgrades feature enabled.";

fn reject(project: &Fixture, args: &[&str]) {
    let lock = project.path().join(cli::LOCK_FILE);
    let before = fs::read(&lock).ok();
    let output = project.run(cli::EXEMPT, &[args, &[cli::REASON_FLAG, REASON]].concat());
    assert_eq!(output.status.code(), Some(2), "{args:?} {output:?}");
    assert_eq!(fs::read(lock).ok(), before);
}

fn exempt(project: &Fixture, rule: &str, path: &str) {
    let output = project.run(
        cli::EXEMPT,
        &[rule, cli::FILE_FLAG, path, cli::REASON_FLAG, REASON],
    );
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn missing_or_ambiguous_tests_and_orphans_cannot_be_exempted() {
    // Reject exemptions for each missing or ambiguous test owner.
    for RejectedCase { name, rule, path } in [
        RejectedCase {
            name: CASE_MIRROR_PATH_AND_ORPHAN_ON_RENAME,
            rule: RULE_61,
            path: SRC_DATABASES_MUTATION_APPLES_PURCHASES_BUY_RS,
        },
        RejectedCase {
            name: CASE_MIRROR_PATH_AND_ORPHAN_ON_RENAME,
            rule: RULE_61,
            path: TESTS_DATABASES_MUTATION_APPLES_TESTS_FOR_BUY_RS,
        },
        RejectedCase {
            name: CASE_MIRROR_PATH_AND_ORPHAN_ON_RENAME,
            rule: RULE_62,
            path: TESTS_MIGRATIONS_TESTS_FOR_0001_REMOVED_RS,
        },
        RejectedCase {
            name: CASE_FULL_SUITE_CANNOT_COVER_INDIVIDUAL_MIGRATIONS,
            rule: RULE_62,
            path: MIGRATIONS_0002_ADD_WEIGHT_SQL,
        },
        RejectedCase {
            name: CASE_MEMBERS_CANNOT_SHARE_A_MIGRATION_TEST,
            rule: RULE_63,
            path: DB_ONE_TESTS_MIGRATIONS_TESTS_FOR_ALL_MIGRATIONS_RS,
        },
        RejectedCase {
            name: CASE_AMBIGUOUS_REVERSIBLE_MIGRATION_NAME,
            rule: RULE_62,
            path: MIGRATIONS_0002_ADD_PRICE_UP_SQL,
        },
        RejectedCase {
            name: CASE_DISABLED_CARGO_DISCOVERY,
            rule: RULE_62,
            path: INITIAL,
        },
    ] {
        // Use an isolated lock for each attempted exemption.
        let project = Fixture::from_project(name);
        reject(&project, &[rule, cli::FILE_FLAG, path]);
    }
}

#[test]
fn file_exemptions_only_cover_the_selected_unverified_connection() {
    let project = Fixture::from_project(CONDITIONAL);
    let listed = listed_tests(&project, &[cli::FEATURES_FLAG, UPGRADES]);
    assert_eq!(listed.matches(": test").count(), 4, "{listed}");

    // Discovery with upgrades enabled does not establish unconditional test coverage.
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_61_62_63], cli::FINDINGS);
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert!(
        rows.iter()
            .all(|row| row["cause"].as_str().unwrap().contains("--file"))
    );
    reject(
        &project,
        &[
            RULE_62,
            cli::FILE_FLAG,
            TESTS_MIGRATIONS_TESTS_FOR_0001_INIT_RS,
        ],
    );
    reject(
        &project,
        &[
            RULE_62,
            cli::FILE_FLAG,
            INITIAL,
            cli::FINGERPRINT_FLAG,
            &ZERO_DIGIT.repeat(SHA256_HEX_LENGTH),
        ],
    );
    exempt(&project, RULE_62, INITIAL);
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_62, INITIAL], cli::SUCCESS);
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows[0]["exemption_reason"], REASON);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_62_63], cli::FINDINGS);
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!(rows[1]["severity"], "review");
    assert_eq!(rows[2]["severity"], "review");
    // Record each file independently to verify that exemptions stay local.
    for FileReview { rule, file } in [
        FileReview {
            rule: RULE_61,
            file: OPERATION,
        },
        FileReview {
            rule: RULE_62,
            file: WEIGHT,
        },
        FileReview {
            rule: RULE_63,
            file: SUITE,
        },
    ] {
        // Bind the reason to this file before exercising the next connection.
        exempt(&project, rule, file);
    }
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_61_62_63], cli::SUCCESS);
    assert_eq!(rows.len(), 4);
    assert!(rows.iter().all(|row| row["severity"] == "exempt"));
}

#[test]
fn comments_ignored_functions_and_unreachable_modules_do_not_count() {
    let project = Fixture::from_project(CASE_UNWIRED_IGNORED_AND_EMPTY_TESTS);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_62_63], cli::FINDINGS);
    assert_eq!(rows.len(), 5, "{rows:?}");
    // No inactive or disconnected declaration can be repaired by an exemption.
    for row in &rows {
        // Use the reported file so rejection cannot be attributed to an unrelated path.
        reject(
            &project,
            &[
                &row[cli::RULE_NUMBER_KEY].to_string(),
                cli::FILE_FLAG,
                row[cli::PATH_KEY].as_str().unwrap(),
            ],
        );
    }
    const INACTIVE_DECLARATIONS: [usize; 3] = [0, 1, 4];
    // Inactive functions must point to the declaration, even inside reachable modules.
    for index in INACTIVE_DECLARATIONS {
        // Attribute the failure to the test declaration itself.
        assert!(
            rows[index]["cause"]
                .as_str()
                .unwrap()
                .contains("test declaration"),
            "{rows:?}"
        );
    }
    const DISCONNECTED_MODULES: [usize; 2] = [2, 3];
    // Distinguish unreachable modules from inactive test functions.
    for index in DISCONNECTED_MODULES {
        // Report the broken module chain even when the test body is valid.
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
    const EXPECTED_SITES: &[Site<'static>] = &[
        Site {
            rule: 61,
            path: SRC_DATABASES_MUTATION_APPLES_PURCHASES_BUY_RS,
        },
        Site {
            rule: 61,
            path: TESTS_DATABASES_MUTATION_APPLES_TESTS_FOR_BUY_RS,
        },
        Site {
            rule: 62,
            path: TESTS_MIGRATIONS_TESTS_FOR_0001_REMOVED_RS,
        },
    ];
    let project = Fixture::from_project(CASE_MIRROR_PATH_AND_ORPHAN_ON_RENAME);
    sites(&project, RULES_61_62, EXPECTED_SITES);
    fs::remove_file(project.path().join(OPERATION)).unwrap();
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_61, FIND_TEST], cli::FINDINGS);
    assert_eq!(rows.len(), 1);
    assert!(rows[0]["cause"].as_str().unwrap().contains("Orphan"));
}

#[test]
fn cargo_target_must_be_enabled() {
    const EXPECTED_SITES: &[Site<'static>] = &[
        Site {
            rule: 62,
            path: INITIAL,
        },
        Site {
            rule: 63,
            path: SUITE,
        },
    ];
    let project = Fixture::from_project(CASE_DISABLED_CARGO_DISCOVERY);
    sites(&project, RULES_62_63, EXPECTED_SITES);
    let manifest = project.read(cli::MANIFEST);
    project.revise(
        cli::MANIFEST,
        format!("{manifest}\n[[test]]\nname = \"upgrade\"\npath = \"tests/migrations/main.rs\"\n"),
    );
    sites(&project, RULES_62_63, &[]);
}

#[test]
fn cargo_required_features_make_the_entire_migration_target_conditional() {
    const EXPECTED_SITES: &[Site<'static>] = &[
        Site {
            rule: 62,
            path: INITIAL,
        },
        Site {
            rule: 63,
            path: SUITE,
        },
    ];
    let project = Fixture::from_project(TARGET_CONDITIONS);
    let default = listed_tests(&project, &[]);
    let enabled = listed_tests(&project, &[cli::FEATURES_FLAG, UPGRADES]);
    // Check discovery under both default and feature-enabled Cargo invocations.
    for test in [APPLES_HAVE_A_KEY, SCHEMA_INCLUDES_PRICES] {
        // Each test must be absent by default and present with the required feature.
        assert!(!default.contains(test), "{default}");
        assert!(enabled.contains(test), "{enabled}");
    }

    // Conditional discovery permits review of these two connections individually.
    sites(&project, RULES_62_63, EXPECTED_SITES);
    exempt(&project, RULE_62, INITIAL);
    exempt(&project, RULE_63, SUITE);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_62_63], cli::SUCCESS);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row["severity"] == "exempt"));

    // An ignored suite must invalidate the previously accepted connection.
    project.revise(SUITE, format!("#[ignore]\n{}", project.read(SUITE)));
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_63], cli::FINDINGS);
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains("Cannot be exempted")
    );
    reject(&project, &[RULE_63, cli::FILE_FLAG, SUITE]);
}

#[test]
fn constant_cfg_and_lint_attributes_preserve_the_active_operation_test() {
    const EXPECTED_SITES: &[Site<'static>] = &[Site {
        rule: 61,
        path: OPERATION,
    }];
    let project = Fixture::from_project(TARGET_CONDITIONS);
    let listed = listed_tests(&project, &[]);
    assert!(listed.contains("lookup_binds_the_id: test"), "{listed}");
    sites(&project, RULE_61, &[]);

    // Keep an untouched copy of the reachable declaration for each guard trial.
    let path = FIND_TEST;
    let source = project.read(path);
    // Each guard disables the same test through a different attribute form.
    for guard in [
        DISABLED_CFG,
        IGNORED_CFG,
        DISABLED_IN_TESTS,
        CFG_ATTR_TEST_ALLOW_DEAD_CODE_CFG,
    ] {
        // Replace the original attribute so guards do not accumulate across trials.
        project.revise(
            path,
            source.replace(TEST_ATTRIBUTE, &format!("{guard}\n#[test]")),
        );
        sites(&project, RULE_61, EXPECTED_SITES);
        reject(&project, &[RULE_61, cli::FILE_FLAG, OPERATION]);
    }
}

#[test]
fn custom_test_binaries_do_not_prove_builtin_test_discovery() {
    const EXPECTED_SITES: &[Site<'static>] = &[Site {
        rule: 61,
        path: SRC_DATABASES_QUERY_ACCOUNTS_FIND_RS,
    }];
    let project = Fixture::from_project(CASE_CUSTOM_HARNESS_SKIPS_DEFAULT_TESTS);
    let operation = SRC_DATABASES_QUERY_ACCOUNTS_FIND_RS;
    let name = REJECTS_AN_INVALID_ACCOUNT_ID_TEST;
    assert!(!listed_tests(&project, &[]).contains(name));
    sites(&project, RULE_61, EXPECTED_SITES);
    reject(&project, &[RULE_61, cli::FILE_FLAG, operation]);

    // Restore the built-in harness and require Cargo and the linter to agree.
    let manifest = project.read(cli::MANIFEST);
    project.revise(cli::MANIFEST, manifest.replace(HARNESS_FALSE, HARNESS_TRUE));
    assert!(listed_tests(&project, &[]).contains(name));
    sites(&project, RULE_61, &[]);
}

#[test]
fn conditional_test_attributes_distinguish_an_unknown_guard_from_a_disabled_test() {
    const EXPECTED_SITES: &[Site<'static>] = &[Site {
        rule: 61,
        path: OPERATION,
    }];
    let project = Fixture::from_project(TARGET_CONDITIONS);
    let path = FIND_TEST;
    let source = project.read(path);
    let guard = CONDITIONAL_UPGRADE_TEST;
    project.revise(
        path,
        source.replace(TEST_ATTRIBUTE, &format!("{guard}\n#[test]")),
    );
    let name = LOOKUP_BINDS_THE_ID_TEST;
    assert!(!listed_tests(&project, &[]).contains(name));
    assert!(listed_tests(&project, &["--features", "upgrades"]).contains(name));
    sites(&project, RULE_61, EXPECTED_SITES);
    exempt(&project, RULE_61, OPERATION);
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_61], cli::SUCCESS);
    assert_eq!(rows[0]["severity"], "exempt");

    // A feature-dependent ignore remains conditional until it becomes unconditional.
    let guard = CFG_ATTR_NOT_FEATURE_UPGRADES_IGNORE;
    project.revise(
        path,
        source.replace(TEST_ATTRIBUTE, &format!("{guard}\n#[test]")),
    );
    assert_eq!(
        project.check_json(&["--rule", "61"], 0)[0]["severity"],
        "exempt"
    );
    project.revise(
        path,
        source.replace(TEST_ATTRIBUTE, CONDITIONALLY_IGNORED_TEST),
    );
    reject(&project, &[RULE_61, cli::FILE_FLAG, OPERATION]);
}

#[test]
fn sql_only_and_rust_only_operations_each_need_a_cargo_test() {
    const EXPECTED_SITES: &[Site<'static>] = &[
        Site {
            rule: 61,
            path: RESTOCK_SQL,
        },
        Site {
            rule: 61,
            path: SRC_DATABASES_MUTATION_APPLES_BUY_RS,
        },
        Site {
            rule: 61,
            path: FIND_SQL,
        },
    ];
    let project = Fixture::from_project(OPERATIONS);
    let listed = listed_tests(&project, &[]);
    assert_eq!(listed.matches(": test").count(), 3, "{listed}");
    sites(&project, RULES_61_62_63, &[]);

    // Hide test evidence and add non-operation siblings to check the exact missing set.
    project.create(cli::GIT_IGNORE, TESTS_DATABASES);
    project.create(SRC_DATABASES_QUERY_APPLES_MOD_SQL, SELECT_1);
    project.create(SRC_DATABASES_QUERY_APPLES_MOD_RS, EMPTY);
    project.create(SRC_DATABASES_QUERY_APPLES_HELPER_PY, EMPTY);
    sites(&project, RULES_61_62_63, EXPECTED_SITES);
    let selected = project.check_json(&[cli::RULE_FLAG, RULE_61, FIND_SQL], cli::FINDINGS);
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0]["path"], FIND_SQL);
    assert!(selected[0]["cause"].as_str().unwrap().contains(FIND_TEST));
    project.assert_default_findings(&[FIND_SQL], OPERATION_TEST_RULE, &selected);
    reject(&project, &[RULE_61, cli::FILE_FLAG, FIND_SQL]);
}

#[test]
fn a_companion_preserves_the_mirror_until_the_last_source_disappears() {
    let project = Fixture::from_project(OPERATIONS);
    project.create(OPERATION, PUB_CONST_FIND_STR_INCLUDE_STR_FIND_SQL);
    sites(&project, RULE_61, &[]);
    fs::remove_file(project.path().join(OPERATION)).unwrap();
    assert!(
        project
            .check_json(&["--rule", "61", FIND_TEST], 0)
            .is_empty()
    );
    fs::remove_file(project.path().join(FIND_SQL)).unwrap();
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_61, FIND_TEST], cli::FINDINGS);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["path"], FIND_TEST);
    assert!(rows[0]["cause"].as_str().unwrap().contains("Orphan"));
}

#[test]
fn file_exemptions_follow_the_current_operation_owner() {
    const EXPECTED_SITES: &[Site<'static>] = &[Site {
        rule: 61,
        path: FIND_SQL,
    }];
    let project = Fixture::from_project(OPERATIONS);
    project.revise(
        FIND_TEST,
        format!(
            "#[cfg(feature = \"upgrades\")]\n{}",
            project.read(FIND_TEST)
        ),
    );
    sites(&project, RULE_61, EXPECTED_SITES);
    exempt(&project, RULE_61, FIND_SQL);
    assert_eq!(
        project.check_json(&["--rule", "61"], 0)[0]["severity"],
        "exempt"
    );

    // The Rust companion becomes the owner when it includes the SQL file.
    project.create(OPERATION, PUB_CONST_FIND_STR_INCLUDE_STR_FIND_SQL);
    let rows = project.check_json(
        &[cli::RULE_FLAG, RULE_61, FIND_SQL, OPERATION, FIND_TEST],
        cli::FINDINGS,
    );
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["path"], OPERATION);
    assert_eq!(rows[0]["severity"], "review");
    reject(&project, &[RULE_61, cli::FILE_FLAG, FIND_SQL]);
    exempt(&project, RULE_61, OPERATION);
    assert_eq!(
        project.check_json(&["--rule", "61", FIND_SQL], 0)[0]["severity"],
        "exempt"
    );
}

#[test]
fn two_operation_roots_cannot_share_the_same_test() {
    let project = Fixture::from_project(OPERATIONS);
    let rust = SRC_DATABASES_MUTATION_APPLES_RESTOCK_RS;
    let companion = SRC_DATABASES_MUTATION_APPLES_RESTOCK_SQL;
    let test = TESTS_DATABASES_MUTATION_APPLES_TESTS_FOR_RESTOCK_RS;
    project.create(rust, PUB_CONST_RESTOCK_STR_INCLUDE_STR_RESTOCK_SQL);
    project.create(companion, project.read(RESTOCK_SQL));
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_61], cli::FINDINGS);
    assert_eq!(rows.len(), 2, "{rows:#?}");
    assert_eq!(rows[0]["path"], RESTOCK_SQL);
    assert_eq!(rows[1]["path"], rust);
    assert!(
        rows.iter()
            .all(|row| row["cause"].as_str().unwrap().contains("Multiple sources"))
    );
    assert_eq!(project.check_json(&["--rule", "61", test], 1), rows);
    assert_eq!(
        project.check_json(&["--rule", "61", RESTOCK_SQL], 1),
        rows[..1]
    );
    assert_eq!(
        project.check_json(&["--rule", "61", companion], 1),
        rows[1..]
    );
    reject(&project, &[RULE_61, cli::FILE_FLAG, RESTOCK_SQL]);
}

#[test]
fn a_member_named_src_owns_its_own_sql_operations() {
    let project = Fixture::from_project(OPERATIONS);
    project.revise(cli::MANIFEST, WORKSPACE_MEMBERS_SRC_RESOLVER_3);
    project.create(SRC_CARGO_TOML, PACKAGE_MANIFEST);
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_61, FIND_SQL], cli::FINDINGS);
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
    let selected = project.check_json(&[cli::RULE_FLAG, RULE_61, FIND_SQL], cli::FINDINGS);
    assert_eq!(
        selected,
        project.check_json(&["--rule", "61", OPERATION], 1)
    );
    assert_eq!(selected[0]["path"], OPERATION);
}

#[test]
fn staged_selection_never_substitutes_worktree_module_evidence() {
    let project = Fixture::from_project(CASE_DISABLED_CARGO_DISCOVERY);
    let result = project.run(
        cli::CHECK,
        &[
            cli::STAGED_FLAG,
            cli::RULE_FLAG,
            RULE_62,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("without --staged"));
}

#[test]
fn same_version_in_another_package_is_not_a_match() {
    const EXPECTED_SITES: &[Site<'static>] = &[
        Site {
            rule: 63,
            path: DB_ONE_TESTS_MIGRATIONS_TESTS_FOR_ALL_MIGRATIONS_RS,
        },
        Site {
            rule: 62,
            path: DB_TWO_MIGRATIONS_0001_INIT_SQL,
        },
    ];
    let project = Fixture::from_project(CASE_MEMBERS_CANNOT_SHARE_A_MIGRATION_TEST);
    sites(&project, RULES_62_63, EXPECTED_SITES);
}

#[test]
fn a_member_migration_directory_requires_a_suite_before_the_first_sql_file() {
    const EXPECTED_SITES: &[Site<'static>] = &[Site {
        rule: 63,
        path: ORCHARD_TESTS_MIGRATIONS_TESTS_FOR_ALL_MIGRATIONS_RS,
    }];
    let project = Fixture::from_project(CASE_MEMBER_MIGRATION_DIRECTORY_WITHOUT_SQL);
    sites(&project, RULES_61_62_63, EXPECTED_SITES);
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_63, ORCHARD_SRC_LIB_RS], cli::SUCCESS);
    assert!(rows.is_empty());
    sites(&project, RULES_61_62, &[]);

    // Removing the migration directory removes the workspace member’s suite obligation.
    project.move_new(ORCHARD_MIGRATIONS, ORCHARD_DOCS).unwrap();
    sites(&project, RULE_63, &[]);
    // A checkout without database evidence should still work when a member is unavailable.
    project.revise(cli::MANIFEST, WORKSPACE_MEMBERS_MISSING);
    sites(&project, RULE_63, &[]);
}

#[test]
fn two_migration_names_must_not_share_one_test() {
    let project = Fixture::from_project(CASE_AMBIGUOUS_REVERSIBLE_MIGRATION_NAME);
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_62], cli::FINDINGS);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(
        rows.iter()
            .all(|row| row["cause"].as_str().unwrap().contains("Multiple sources"))
    );
}

#[test]
fn untracked_ignored_test_does_not_cover_an_operation() {
    const EXPECTED_SITES: &[Site<'static>] = &[Site {
        rule: 61,
        path: SRC_DATABASES_QUERY_APPLES_FIND_BY_ID_RS,
    }];
    let project = Fixture::from_project(CASE_WIRED_QUERY_MUTATION_AND_MIGRATIONS);
    let name = TESTS_DATABASES_QUERY_APPLES_TESTS_FOR_FIND_BY_ID_RS;
    project.create(cli::GIT_IGNORE, format!("{name}\n"));
    sites(&project, RULE_61, EXPECTED_SITES);
    assert!(
        Command::new("git")
            .current_dir(project.path())
            .args(["add", "-f", name])
            .status()
            .unwrap()
            .success()
    );
    sites(&project, RULE_61, &[]);
}

#[test]
fn existing_exemptions_cannot_cover_missing_ignored_or_disconnected_tests() {
    let project = Fixture::from_project(CONDITIONAL);
    // Record each file independently to verify that exemptions stay local.
    for FileReview { rule, file } in [
        FileReview {
            rule: RULE_61,
            file: OPERATION,
        },
        FileReview {
            rule: RULE_62,
            file: INITIAL,
        },
        FileReview {
            rule: RULE_62,
            file: WEIGHT,
        },
        FileReview {
            rule: RULE_63,
            file: SUITE,
        },
    ] {
        // Record the original conditional connection before removing its evidence.
        exempt(&project, rule, file);
    }
    fs::remove_file(project.path().join(FIND_TEST)).unwrap();
    project.revise(
        TESTS_MIGRATIONS_TESTS_FOR_0001_INIT_RS,
        TEST_IGNORE_FN_IGNORED,
    );
    project.revise(TESTS_MIGRATIONS_TESTS_FOR_0002_WEIGHT_RS, COMMENTED_TEST);
    project.revise(
        TESTS_MIGRATIONS_MAIN_RS,
        project
            .read(TESTS_MIGRATIONS_MAIN_RS)
            .replace(MOD_TESTS_FOR_ALL_MIGRATIONS, EMPTY),
    );
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_61_62_63], cli::FINDINGS);
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert!(
        rows.iter()
            .all(|r| r["severity"] == "review" && r["exemption_reason"].is_null())
    );
    // Each broken connection must reject both a saved decision and a fresh request.
    for row in rows {
        // Check the explanation as well as the failure exit code.
        assert!(
            row["cause"]
                .as_str()
                .unwrap()
                .contains("Cannot be exempted")
        );
        reject(
            &project,
            &[
                &row[cli::RULE_NUMBER_KEY].to_string(),
                cli::FILE_FLAG,
                row[cli::PATH_KEY].as_str().unwrap(),
            ],
        );
    }
}

#[test]
fn database_test_rules_require_file_scope_and_reject_old_locks() {
    let project = Fixture::from_project(CONDITIONAL);
    // Database test obligations cannot be cleared for an entire repository or directory.
    for number in [RULE_61, RULE_62, RULE_63] {
        // Try both broad scopes for the same rule before moving to the next one.
        reject(&project, &[number, cli::REPOSITORY_FLAG]);
        reject(&project, &[number, cli::DIRECTORY_FLAG, MIGRATIONS]);
    }
    // Use fingerprints emitted by the previous source-scoped implementation.
    project.create(cli::LOCK_FILE, project.read(PREVIOUS_LOCK_JSON));
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_62], cli::FINDINGS);
    assert_eq!(rows.len(), 5);
    assert!(rows[..2].iter().all(|row| row["severity"] == "review"));
    assert!(rows[2..].iter().all(|row| row["severity"] == "stale"));

    // Use the current file digest when renewing a stale migration decision.
    let pin = project.fingerprint(MIGRATION_TEST_RULE, &[cli::FILE_FLAG, INITIAL]);
    assert!(
        project
            .run(
                "exempt",
                &[
                    "62",
                    "--file",
                    INITIAL,
                    "--reason",
                    REASON,
                    "--fingerprint",
                    &pin
                ]
            )
            .status
            .success()
    );
    let rows = project.check_json(&[cli::RULE_FLAG, RULE_62], cli::FINDINGS);
    assert_eq!(rows[0]["severity"], "exempt");
    assert_eq!(rows.len(), 4);
    assert!(rows[2..].iter().all(|row| row["severity"] == "stale"));
    assert_eq!(rows[1]["severity"], "review");
}

#[test]
fn catalog_only_offers_database_test_fingerprints_for_files() {
    let project = Fixture::from_project(CONDITIONAL);
    let catalog = |args: &[&str]| {
        // Run the public catalog command with and without a concrete file scope.
        let output = project.run(cli::LIST_RULES, &[args, cli::JSON_OUTPUT].concat());
        assert!(output.status.success(), "{output:?}");
        let rules: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        // boring:reason[24] Retain the three database test entries for repeated policy and fingerprint comparisons.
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
    let files = catalog(&[cli::FILE_FLAG, INITIAL]);
    assert_eq!(files.len(), 3);
    let migration = files
        .iter()
        .find(|row| row[cli::NUMBER_KEY] == MIGRATION_TEST_RULE)
        .unwrap();
    let fingerprint = migration[cli::FINGERPRINT_KEY].as_str().unwrap();
    let result = project.run(
        cli::EXEMPT,
        &[
            RULE_62,
            cli::FILE_FLAG,
            INITIAL,
            cli::REASON_FLAG,
            REASON,
            cli::FINGERPRINT_FLAG,
            fingerprint,
        ],
    );
    assert!(result.status.success(), "{result:?}");
}

const DIRECTORY_POLICY: &str = "boring-linter.json";
const SKIP_QUERY_TESTS: &str = r#"{"skip_directories":["tests/databases/query"]}"#;
const SKIP_MIGRATIONS: &str = r#"{"skip_directories":["migrations","tests/migrations"]}"#;
const EMPTY_POLICY: &str = "{}";
const CUSTOM_BOUNDARY: &str = "custom.json";

#[test]
fn skipped_test_subtree_cannot_satisfy_a_selected_operation() {
    let project = Fixture::from_project(CASE_WIRED_QUERY_MUTATION_AND_MIGRATIONS);
    project.create(DIRECTORY_POLICY, SKIP_QUERY_TESTS);
    let full = project.check_json(&[cli::RULE_FLAG, RULE_61], cli::FINDINGS);
    assert_eq!(full.len(), 1);
    assert_eq!(full[0]["path"], SRC_DATABASES_QUERY_APPLES_FIND_BY_ID_RS);
    let selected = project.check_json(
        &[
            cli::RULE_FLAG,
            RULE_61,
            SRC_DATABASES_QUERY_APPLES_FIND_BY_ID_RS,
        ],
        cli::FINDINGS,
    );
    assert_eq!(selected, full);
    // The custom configuration must supply the same boundary during counterpart discovery.
    project.revise(DIRECTORY_POLICY, EMPTY_POLICY);
    project.create(CUSTOM_BOUNDARY, SKIP_QUERY_TESTS);
    let explicit = project.check_json(
        &[
            cli::RULE_FLAG,
            RULE_61,
            cli::CONFIG_FLAG,
            CUSTOM_BOUNDARY,
            SRC_DATABASES_QUERY_APPLES_FIND_BY_ID_RS,
        ],
        cli::FINDINGS,
    );
    assert_eq!(explicit, full);
}

#[test]
fn skipped_migration_tree_does_not_require_a_suite_in_the_parent() {
    let project = Fixture::from_project(CASE_WIRED_QUERY_MUTATION_AND_MIGRATIONS);
    project.create(DIRECTORY_POLICY, SKIP_MIGRATIONS);
    sites(&project, RULES_62_63, &[]);
}
