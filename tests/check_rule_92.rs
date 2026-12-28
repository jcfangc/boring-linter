// Classify the same concurrency test path by whether its declaration can run.
struct TestBody {
    source: &'static str,
    expected: &'static str,
}
const INACTIVE_BODIES: &[TestBody] = &[
    TestBody {
        source: EMPTY,
        expected: TEST_DECLARATION,
    },
    TestBody {
        source: COMMENTED_TEST,
        expected: TEST_DECLARATION,
    },
    TestBody {
        source: IGNORED_TEST,
        expected: TEST_DECLARATION,
    },
    TestBody {
        source: DISABLED_TEST,
        expected: TEST_DECLARATION,
    },
    TestBody {
        source: CFG_FEATURE_POSTGRES_TEST_FN_CONDITIONAL,
        expected: CONDITIONAL_TEST_WIRING,
    },
];

// A Cargo target setting can affect several operations at once.
struct CargoSetting {
    setting: &'static str,
    expected: &'static str,
}
const TARGET_SETTINGS: &[CargoSetting] = &[
    CargoSetting {
        setting: HARNESS_FALSE,
        expected: MODULE_PATH,
    },
    CargoSetting {
        setting: TEST_FALSE,
        expected: MODULE_PATH,
    },
    CargoSetting {
        setting: REQUIRED_FEATURES_POSTGRES,
        expected: CONDITIONAL_TEST_WIRING,
    },
];

const CONFIRM_INDEX: usize = 1;
pub mod cli;

use std::fs;
use std::process::Command;

use cli::Fixture;

const AUTOTESTS_FALSE: &str = "autotests = false";
const AUTOTESTS_TRUE: &str = "autotests = true";
const CASE_ORDERS: &str = "orders";
const CASE_WORKSPACE: &str = "workspace";
const CFG_FEATURE_POSTGRES_TEST_FN_CONDITIONAL: &str =
    r#"#[cfg(feature = "postgres")] #[test] fn conditional() {}"#;
const COMMENTED_TEST: &str = "// #[test] fn comment_only() {}";
const CONDITIONAL_TEST_WIRING: &str = "conditional test wiring";
const DATABASES_MUTATION_ORDERS: &str = "databases/mutation/orders";
const DATABASES_MUTATION_ORDERS_CANCEL_SQL: &str = "databases/mutation/orders/cancel.sql";
const DISABLED_TEST: &str = "#[cfg(any())] #[test] fn disabled() {}";
const EMPTY: &str = "";
const EXPLAINED_CONCURRENCY_TEST: &str =
    "        // boring:reason[92] Read races run in the service suite.\n        \"UPDATE";
const EXPLAINED_SHARED_WRITE: &str =
    "-- boring:reason[91] The order revision serializes status changes.
INSERT INTO orders (id, status, revision) VALUES ($1, 'cancelled', 1)
ON CONFLICT (id) DO UPDATE SET status = excluded.status, revision = orders.revision + 1;";
const HARNESS_FALSE: &str = "harness = false";
const IGNORED_TEST: &str = "#[ignore] #[test] fn skipped() {}";
const INLINE_CANCEL: &str =
    r#"fn cancel() { sqlx::query("UPDATE orders SET status = 'cancelled' WHERE id = $1"); }"#;
const MERGE_WRITE: &str = "MERGE INTO orders USING confirmations ON orders.id = confirmations.id
WHEN MATCHED THEN
-- boring:reason[91] The order revision serializes status changes.
UPDATE SET status = 'confirmed', revision = orders.revision + 1;";
const MODULE_PATH: &str = "module path";
const MOD_CONCURRENCY_TESTS_FOR_CANCEL: &str = "mod concurrency_tests_for_cancel;";
const REASON_CI_RACES_THESE_OPERATIONS_IN_A_SEPARATE: &str =
    "CI races these operations in a separate database suite.";
const REQUIRED_FEATURES_POSTGRES: &str = r#"required-features = ["postgres"]"#;
const RULES_60_91_92: &str = "60,91,92";
const RULES_61_92: &str = "61,92";
const RULES_91_92: &str = "91,92";
const RULE_92: &str = "92";
const SRC_DATABASES_MUTATION_ORDERS_CANCEL_RS: &str = "src/databases/mutation/orders/cancel.rs";
const STORE_CARGO_TOML: &str = "store/Cargo.toml";
const STORE_DATABASES_MUTATION: &str = "store/databases/mutation";
const TEST: &str = "test";
const TEST_DECLARATION: &str = "test declaration";
const TEST_FALSE: &str = "test = false";
const UPDATE: &str = "        \"UPDATE";
const UPDATE_ORDERS_SET_PAID_TRUE_WHERE_ID_1: &str = "UPDATE orders SET paid = true WHERE id = $1;";

const CANCEL: &str = "src/databases/mutation/orders/cancel.sql";
const CONFIRM: &str = "src/databases/mutation/orders/confirm.SQL";
const CANCEL_TEST: &str = "tests/databases/mutation/orders/concurrency_tests_for_cancel.rs";
const CONFIRM_TEST: &str = "tests/databases/mutation/orders/concurrency_tests_for_confirm.rs";
const TARGET: &str = "tests/databases/main.rs";
const ACKNOWLEDGE: &str = "store/databases/mutation/orders/acknowledge.sql";
const READ: &str = "store/databases/query/orders/read.rs";
const RULE: &[&str] = &["--rule", "92"];

#[test]
fn cargo_discovers_each_test_and_the_ordinary_mirrors_remain_independent() {
    let project = Fixture::from_project(CASE_ORDERS);
    let listed = Command::new(cli::CARGO)
        .current_dir(project.path())
        .env(cli::CARGO_TARGET_ENV, project.path().join(cli::BUILD_DIR))
        .args([
            TEST,
            cli::OFFLINE_FLAG,
            cli::TESTS_FLAG,
            cli::END_OPTIONS,
            cli::LIST_FLAG,
        ])
        .output()
        .unwrap();
    assert!(listed.status.success(), "{listed:?}");
    let tests = String::from_utf8(listed.stdout).unwrap();
    assert_eq!(tests.matches(": test").count(), 4, "{tests}");
    assert!(tests.contains("concurrency_tests_for_cancel::"));
    assert!(tests.contains("concurrency_tests_for_confirm::"));
    assert!(project.check_json(&["--rule", "61,92"], 0).is_empty());
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_91_92], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(91, 1), cli::site(91, 2)],
        "{rows:#?}"
    );

    // Hide only the cancellation test so the neighboring writer stays covered.
    project.create(cli::GIT_IGNORE, format!("{CANCEL_TEST}\n"));
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_61_92], cli::FINDINGS);
    assert_eq!(Fixture::sites(&rows), [cli::site(92, 1)], "{rows:#?}");
    assert_eq!(rows[0]["path"], CANCEL);
    assert_eq!(rows[0]["rule"], "DATABASE_CONCURRENCY_TEST");
    assert_eq!(rows[0]["severity"], "review");
    assert!(rows[0]["cause"].as_str().unwrap().contains(CANCEL_TEST));
}

#[test]
fn distinct_operation_roots_cannot_share_a_mirror_but_companions_can() {
    let project = Fixture::from_project(CASE_ORDERS);
    project.revise(SRC_DATABASES_MUTATION_ORDERS_CANCEL_RS, INLINE_CANCEL);
    assert!(project.check_json(RULE, 0).is_empty());

    // A second operation root competes for the same test, unlike a Rust companion.
    let second = DATABASES_MUTATION_ORDERS_CANCEL_SQL;
    fs::create_dir_all(project.path().join(DATABASES_MUTATION_ORDERS)).unwrap();
    project.create(second, project.read(CANCEL));
    let rows = project.check_json(RULE, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(92, 1), cli::site(92, 1)],
        "{rows:#?}"
    );
    assert_eq!(rows[0]["path"], second);
    assert_eq!(rows[1]["path"], "src/databases/mutation/orders/cancel.rs");
    assert!(rows.iter().all(|row| {
        let cause = row["cause"].as_str().unwrap();
        cause.contains("Multiple sources") && cause.contains(CANCEL_TEST)
    }));

    // A local explanation at the second root must leave the first writer visible.
    project.revise(
        second,
        format!(
            "-- boring:reason[92] The root operation runs in the service suite.\n{}",
            project.read(second)
        ),
    );
    assert_eq!(project.check_json(RULE, 1), rows[1..]);
}

#[test]
fn disconnected_ignored_empty_and_conditional_tests_need_review() {
    let project = Fixture::from_project(CASE_ORDERS);
    let target = project.read(TARGET);
    project.revise(
        TARGET,
        target.replace(MOD_CONCURRENCY_TESTS_FOR_CANCEL, EMPTY),
    );
    // Test declarations in an ordinary sibling cannot fill either gap.
    // Distinguish disabled declarations from conditional test wiring.
    for &TestBody { source, expected } in INACTIVE_BODIES {
        // Replace only the test source so module discovery stays constant.
        project.revise(CONFIRM_TEST, source);
        let rows = project.check_json(RULE, cli::FINDINGS);
        assert_eq!(
            Fixture::sites(&rows),
            [cli::site(92, 1), cli::site(92, 2)],
            "{rows:#?}"
        );
        assert_eq!(rows[0]["path"], CANCEL);
        assert!(rows[0]["cause"].as_str().unwrap().contains("module path"));
        assert_eq!(rows[1]["path"], CONFIRM);
        let cause = rows[CONFIRM_INDEX][cli::CAUSE_KEY].as_str().unwrap();
        assert!(
            cause.contains(expected) && cause.contains(CONFIRM_TEST),
            "{cause}"
        );
    }
}

#[test]
fn cargo_features_and_disabled_harnesses_affect_the_whole_target() {
    let project = Fixture::from_project(CASE_ORDERS);
    let manifest = project.read(cli::MANIFEST);
    // The files and module chain remain present under all three target settings.
    // Cargo target options can disconnect otherwise valid test functions.
    for &CargoSetting { setting, expected } in TARGET_SETTINGS {
        // Use the original manifest for each setting to avoid duplicate target declarations.
        project.revise(
            cli::MANIFEST,
            format!("{manifest}\n[[test]]\nname = \"databases\"\npath = \"{TARGET}\"\n{setting}\n"),
        );
        let rows = project.check_json(RULE, cli::FINDINGS);
        assert_eq!(
            Fixture::sites(&rows),
            [cli::site(92, 1), cli::site(92, 2)],
            "{rows:#?}"
        );
        assert!(
            rows.iter()
                .all(|row| row["cause"].as_str().unwrap().contains(expected)),
            "{rows:#?}"
        );
    }
}

#[test]
fn only_the_owning_package_can_connect_a_workspace_test() {
    let project = Fixture::from_project(CASE_WORKSPACE);
    let rows = project.check_json(RULE, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(92, 1), cli::site(92, 3)],
        "{rows:#?}"
    );
    assert_eq!(rows[0]["path"], ACKNOWLEDGE);
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains("store/tests/databases/mutation/orders/concurrency_tests_for_acknowledge.rs")
    );
    assert_eq!(rows[1]["path"], READ);
    let cause = rows[CONFIRM_INDEX][cli::CAUSE_KEY].as_str().unwrap();
    assert!(cause.contains("module path"), "{cause}");
    assert!(cause.contains("store/tests/databases/query/orders/concurrency_tests_for_read.rs"));

    // Re-enable automatic discovery only in the member owning the missing test.
    let manifest = STORE_CARGO_TOML;
    project.revise(
        manifest,
        project
            .read(manifest)
            .replace(AUTOTESTS_FALSE, AUTOTESTS_TRUE),
    );
    assert_eq!(project.check_json(RULE, 1), rows[..1]);
}

#[test]
fn local_sql_and_sqlx_reasons_preserve_the_other_operation_as_evidence() {
    let project = Fixture::from_project(CASE_WORKSPACE);
    let query = project.read(READ);
    project.revise(READ, query.replace(UPDATE, EXPLAINED_CONCURRENCY_TEST));
    let rows = project.check_json(RULE, cli::FINDINGS);
    assert_eq!(Fixture::sites(&rows), [cli::site(92, 1)], "{rows:#?}");
    assert_eq!(rows[0]["path"], ACKNOWLEDGE);
    project.revise(
        ACKNOWLEDGE,
        format!(
            "-- boring:reason[92] Acknowledgements use the service suite.\n{}",
            project.read(ACKNOWLEDGE)
        ),
    );
    assert!(project.check_json(RULE, 0).is_empty());
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_91_92], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(91, 2), cli::site(91, 4)],
        "{rows:#?}"
    );
}

#[test]
fn conflict_and_merge_updates_sharing_two_columns_need_one_test_per_operation() {
    let project = Fixture::from_project(CASE_ORDERS);
    project.create(cli::GIT_IGNORE, format!("{CANCEL_TEST}\n{CONFIRM_TEST}\n"));
    project.revise(CANCEL, EXPLAINED_SHARED_WRITE);
    project.revise(CONFIRM, MERGE_WRITE);
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_60_91_92], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(92, 2), cli::site(92, 4)],
        "{rows:#?}"
    );
    assert_eq!(rows[0]["path"], CANCEL);
    assert_eq!(rows[1]["path"], CONFIRM);
}

#[test]
fn file_and_directory_exemptions_apply_to_writes() {
    let project = Fixture::from_project(CASE_WORKSPACE);
    // Each exception applies to the SQL or Rust write, independent of the missing test file.
    // Exercise each scope with its own path so a swapped selector cannot pass.
    for cli::Scope { flag: scope, path } in [
        cli::Scope {
            flag: cli::FILE_FLAG,
            path: READ,
        },
        cli::Scope {
            flag: cli::DIRECTORY_FLAG,
            path: STORE_DATABASES_MUTATION,
        },
    ] {
        // The separate race suite covers only the exact scope being registered.
        let output = project.run(
            cli::EXEMPT,
            &[
                RULE_92,
                scope,
                path,
                cli::REASON_FLAG,
                REASON_CI_RACES_THESE_OPERATIONS_IN_A_SEPARATE,
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let rows = project.check_json(RULE, cli::SUCCESS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(92, 1), cli::site(92, 3)],
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| row["severity"] == "exempt"));
}

#[test]
fn a_single_operation_and_a_repository_without_cargo_need_no_test() {
    let project = Fixture::from_project(CASE_ORDERS);
    project.create(cli::GIT_IGNORE, format!("{CANCEL_TEST}\n{CONFIRM_TEST}\n"));
    let confirm = project.read(CONFIRM);
    project.revise(CONFIRM, UPDATE_ORDERS_SET_PAID_TRUE_WHERE_ID_1);
    assert!(project.check_json(RULE, 0).is_empty());

    // Restore competing writers and remove the manifest to isolate Cargo discovery.
    project.revise(CONFIRM, confirm);
    fs::remove_file(project.path().join(cli::MANIFEST)).unwrap();
    let rows = project.check_json(&[cli::RULE_FLAG, RULES_91_92], cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [cli::site(91, 1), cli::site(91, 2)],
        "{rows:#?}"
    );
}

#[test]
fn explicit_partial_scans_cannot_use_worktree_test_evidence() {
    let project = Fixture::from_project(CASE_ORDERS);
    // Both selectors omit evidence needed to assess all writers and tests.
    for option in [cli::STAGED_FLAG, CANCEL] {
        // A partial scan must reject the request before reporting incomplete evidence.
        let output = project.run(
            cli::CHECK,
            &[cli::RULE_FLAG, RULE_92, cli::FORMAT_FLAG, cli::JSON, option],
        );
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("92"));
    }
}

const PYTEST_AND_CONCURRENCY: &str = "29,92";
const PYTEST_MODULE: &str = "pytest.py";
const PYTEST_MARKER: &str = "pytest-invoked";
const RECORD_INVOCATION: &str = "from pathlib import Path\nPath('pytest-invoked').touch()\n";

#[test]
fn invalid_partial_request_must_not_execute_project_python() {
    let project = Fixture::from_project(CASE_ORDERS);
    project.create(PYTEST_MODULE, RECORD_INVOCATION);
    let output = project.run(
        cli::CHECK,
        &[cli::RULE_FLAG, PYTEST_AND_CONCURRENCY, CANCEL],
    );
    assert!(!project.path().join(PYTEST_MARKER).exists());
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("92"));
}

const PARTIAL_CONFIG: &str = "selection.json";
#[test]
fn configuration_selectors_require_the_same_preflight_as_cli_paths() {
    let project = Fixture::from_project(CASE_ORDERS);
    project.create(PYTEST_MODULE, RECORD_INVOCATION);
    project.create(
        PARTIAL_CONFIG,
        serde_json::json!({"files":[CANCEL]}).to_string(),
    );
    let output = project.run(
        cli::CHECK,
        &[
            cli::RULE_FLAG,
            PYTEST_AND_CONCURRENCY,
            cli::CONFIG_FLAG,
            PARTIAL_CONFIG,
        ],
    );
    assert!(!project.path().join(PYTEST_MARKER).exists());
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("92"));
}

#[test]
fn earliest_shared_assignment_owns_test_even_when_sorted_last() {
    const WRITES: &str = "UPDATE orders SET z=1;\nUPDATE orders SET a=1;";
    const PEER: &str = "UPDATE orders SET a=2, z=2;";
    let project = Fixture::from_project(CASE_ORDERS);
    project.revise(CANCEL, WRITES);
    project.revise(CONFIRM, PEER);
    project.revise(CANCEL_TEST, EMPTY);
    let rows = project.check_json(RULE, cli::FINDINGS);
    assert_eq!(Fixture::sites(&rows), [cli::site(92, 1)], "{rows:#?}");
}
