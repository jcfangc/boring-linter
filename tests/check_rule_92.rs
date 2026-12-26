mod test_support_for_cli;

use std::fs;
use std::process::Command;

use test_support_for_cli::Fixture;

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
    let project = Fixture::from_project("orders");
    let listed = Command::new("cargo")
        .current_dir(project.path())
        .env("CARGO_TARGET_DIR", project.path().join("target"))
        .args(["test", "--offline", "--tests", "--", "--list"])
        .output()
        .unwrap();
    assert!(listed.status.success(), "{listed:?}");
    let tests = String::from_utf8(listed.stdout).unwrap();
    assert_eq!(tests.matches(": test").count(), 4, "{tests}");
    assert!(tests.contains("concurrency_tests_for_cancel::"));
    assert!(tests.contains("concurrency_tests_for_confirm::"));
    assert!(project.check_json(&["--rule", "61,92"], 0).is_empty());
    let rows = project.check_json(&["--rule", "91,92"], 1);
    assert_eq!(Fixture::sites(&rows), [(91, 1), (91, 2)], "{rows:#?}");

    project.write(".gitignore", format!("{CANCEL_TEST}\n"));
    let rows = project.check_json(&["--rule", "61,92"], 1);
    assert_eq!(Fixture::sites(&rows), [(92, 1)], "{rows:#?}");
    assert_eq!(rows[0]["path"], CANCEL);
    assert_eq!(rows[0]["rule"], "DATABASE_CONCURRENCY_TEST");
    assert_eq!(rows[0]["severity"], "review");
    assert!(rows[0]["cause"].as_str().unwrap().contains(CANCEL_TEST));
}

#[test]
fn distinct_operation_roots_cannot_share_a_mirror_but_companions_can() {
    let project = Fixture::from_project("orders");
    project.write(
        "src/databases/mutation/orders/cancel.rs",
        r#"fn cancel() { sqlx::query("UPDATE orders SET status = 'cancelled' WHERE id = $1"); }"#,
    );
    assert!(project.check_json(RULE, 0).is_empty());

    let second = "databases/mutation/orders/cancel.sql";
    fs::create_dir_all(project.path().join("databases/mutation/orders")).unwrap();
    project.write(second, project.read(CANCEL));
    let rows = project.check_json(RULE, 1);
    assert_eq!(Fixture::sites(&rows), [(92, 1), (92, 1)], "{rows:#?}");
    assert_eq!(rows[0]["path"], second);
    assert_eq!(rows[1]["path"], "src/databases/mutation/orders/cancel.rs");
    assert!(rows.iter().all(|row| {
        let cause = row["cause"].as_str().unwrap();
        cause.contains("Multiple sources") && cause.contains(CANCEL_TEST)
    }));

    project.write(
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
    let project = Fixture::from_project("orders");
    let target = project.read(TARGET);
    project.write(
        TARGET,
        target.replace("mod concurrency_tests_for_cancel;", ""),
    );
    // Test declarations in an ordinary sibling cannot fill either gap.
    for (source, expected) in [
        ("", "test declaration"),
        ("// #[test] fn comment_only() {}", "test declaration"),
        ("#[ignore] #[test] fn skipped() {}", "test declaration"),
        ("#[cfg(any())] #[test] fn disabled() {}", "test declaration"),
        (
            r#"#[cfg(feature = "postgres")] #[test] fn conditional() {}"#,
            "conditional test wiring",
        ),
    ] {
        project.write(CONFIRM_TEST, source);
        let rows = project.check_json(RULE, 1);
        assert_eq!(Fixture::sites(&rows), [(92, 1), (92, 2)], "{rows:#?}");
        assert_eq!(rows[0]["path"], CANCEL);
        assert!(rows[0]["cause"].as_str().unwrap().contains("module path"));
        assert_eq!(rows[1]["path"], CONFIRM);
        let cause = rows[1]["cause"].as_str().unwrap();
        assert!(
            cause.contains(expected) && cause.contains(CONFIRM_TEST),
            "{cause}"
        );
    }
}

#[test]
fn cargo_features_and_disabled_harnesses_affect_the_whole_target() {
    let project = Fixture::from_project("orders");
    let manifest = project.read("Cargo.toml");
    // The files and module chain remain present under all three target settings.
    for (setting, expected) in [
        ("harness = false", "module path"),
        ("test = false", "module path"),
        (
            r#"required-features = ["postgres"]"#,
            "conditional test wiring",
        ),
    ] {
        project.write(
            "Cargo.toml",
            format!("{manifest}\n[[test]]\nname = \"databases\"\npath = \"{TARGET}\"\n{setting}\n"),
        );
        let rows = project.check_json(RULE, 1);
        assert_eq!(Fixture::sites(&rows), [(92, 1), (92, 2)], "{rows:#?}");
        assert!(
            rows.iter()
                .all(|row| row["cause"].as_str().unwrap().contains(expected)),
            "{rows:#?}"
        );
    }
}

#[test]
fn only_the_owning_package_can_connect_a_workspace_test() {
    let project = Fixture::from_project("workspace");
    let rows = project.check_json(RULE, 1);
    assert_eq!(Fixture::sites(&rows), [(92, 1), (92, 3)], "{rows:#?}");
    assert_eq!(rows[0]["path"], ACKNOWLEDGE);
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains("store/tests/databases/mutation/orders/concurrency_tests_for_acknowledge.rs")
    );
    assert_eq!(rows[1]["path"], READ);
    let cause = rows[1]["cause"].as_str().unwrap();
    assert!(cause.contains("module path"), "{cause}");
    assert!(cause.contains("store/tests/databases/query/orders/concurrency_tests_for_read.rs"));

    let manifest = "store/Cargo.toml";
    project.write(
        manifest,
        project
            .read(manifest)
            .replace("autotests = false", "autotests = true"),
    );
    assert_eq!(project.check_json(RULE, 1), rows[..1]);
}

#[test]
fn local_sql_and_sqlx_reasons_preserve_the_other_operation_as_evidence() {
    let project = Fixture::from_project("workspace");
    let query = project.read(READ);
    project.write(
        READ,
        query.replace(
            "        \"UPDATE",
            "        // boring:reason[92] Read races run in the service suite.\n        \"UPDATE",
        ),
    );
    let rows = project.check_json(RULE, 1);
    assert_eq!(Fixture::sites(&rows), [(92, 1)], "{rows:#?}");
    assert_eq!(rows[0]["path"], ACKNOWLEDGE);
    project.write(
        ACKNOWLEDGE,
        format!(
            "-- boring:reason[92] Acknowledgements use the service suite.\n{}",
            project.read(ACKNOWLEDGE)
        ),
    );
    assert!(project.check_json(RULE, 0).is_empty());
    let rows = project.check_json(&["--rule", "91,92"], 1);
    assert_eq!(Fixture::sites(&rows), [(91, 2), (91, 4)], "{rows:#?}");
}

#[test]
fn conflict_and_merge_updates_sharing_two_columns_need_one_test_per_operation() {
    let project = Fixture::from_project("orders");
    project.write(".gitignore", format!("{CANCEL_TEST}\n{CONFIRM_TEST}\n"));
    project.write(
        CANCEL,
        "-- boring:reason[91] The order revision serializes status changes.
INSERT INTO orders (id, status, revision) VALUES ($1, 'cancelled', 1)
ON CONFLICT (id) DO UPDATE SET status = excluded.status, revision = orders.revision + 1;",
    );
    project.write(
        CONFIRM,
        "MERGE INTO orders USING confirmations ON orders.id = confirmations.id
WHEN MATCHED THEN
-- boring:reason[91] The order revision serializes status changes.
UPDATE SET status = 'confirmed', revision = orders.revision + 1;",
    );
    let rows = project.check_json(&["--rule", "60,91,92"], 1);
    assert_eq!(Fixture::sites(&rows), [(92, 2), (92, 4)], "{rows:#?}");
    assert_eq!(rows[0]["path"], CANCEL);
    assert_eq!(rows[1]["path"], CONFIRM);
}

#[test]
fn file_and_directory_exemptions_apply_to_writes() {
    let project = Fixture::from_project("workspace");
    // Each exception applies to the SQL or Rust write, independent of the missing test file.
    for (scope, path) in [
        ("--file", READ),
        ("--directory", "store/databases/mutation"),
    ] {
        let output = project.run(
            "exempt",
            &[
                "92",
                scope,
                path,
                "--reason",
                "CI races these operations in a separate database suite.",
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let rows = project.check_json(RULE, 0);
    assert_eq!(Fixture::sites(&rows), [(92, 1), (92, 3)], "{rows:#?}");
    assert!(rows.iter().all(|row| row["severity"] == "exempt"));
}

#[test]
fn a_single_operation_and_a_repository_without_cargo_need_no_test() {
    let project = Fixture::from_project("orders");
    project.write(".gitignore", format!("{CANCEL_TEST}\n{CONFIRM_TEST}\n"));
    let confirm = project.read(CONFIRM);
    project.write(CONFIRM, "UPDATE orders SET paid = true WHERE id = $1;");
    assert!(project.check_json(RULE, 0).is_empty());

    project.write(CONFIRM, confirm);
    fs::remove_file(project.path().join("Cargo.toml")).unwrap();
    let rows = project.check_json(&["--rule", "91,92"], 1);
    assert_eq!(Fixture::sites(&rows), [(91, 1), (91, 2)], "{rows:#?}");
}

#[test]
fn explicit_partial_scans_cannot_use_worktree_test_evidence() {
    let project = Fixture::from_project("orders");
    // Both selectors omit evidence needed to assess all writers and tests.
    for option in ["--staged", CANCEL] {
        let output = project.run("check", &["--rule", "92", "--format", "json", option]);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("92"));
    }
}
