mod test_support_for_cli;

use test_support_for_cli::Fixture;

const OPS: &str = "tests/databases/main.rs";
const MIGRATIONS: &str = "tests/migrations/tests_for_all_migrations.rs";
const RULE: &[&str] = &["--rule", "96"];

#[test]
fn sqlx_automatic_database_parameters_pass_on_a_real_project() {
    let project = Fixture::from_project("isolated");
    assert!(project.check_json(RULE, 0).is_empty());
}

#[test]
fn the_runtime_attribute_alone_does_not_request_a_database() {
    let project = Fixture::from_project("review");
    let rows = project.check_json(RULE, 1);
    assert_eq!(
        Fixture::sites(&rows),
        [(96, 2), (96, 5), (96, 24), (96, 5), (96, 9)],
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| row["rule"] == "SQLX_TEST_DATABASE"));
    let mut default = project.check_json(&[], 1);
    default.retain(|r| r["rule_number"] == 96);
    assert_eq!(rows, default);
}

#[test]
fn only_exact_suite_paths_in_a_workspace_are_checked() {
    let project = Fixture::empty("suite-roots");
    // Match path components in workspace members and single-file integration targets.
    for path in [
        "member/tests/databases.rs",
        "member/tests/migrations.rs",
        "member/tests/databases/mutation/items/concurrency_tests_for_buy.rs",
        "member/src/databases.rs",
        "member/tests/database_helpers.rs",
        "member/tests/databases_extra/foo.rs",
        "member/tests/ordinary.rs",
    ] {
        std::fs::create_dir_all(project.path().join(path).parent().unwrap()).unwrap();
        project.write(path, "#[test] fn demo() {}");
    }
    let rows = project.check_json(RULE, 1);
    assert_eq!(rows.len(), 3, "{rows:#?}");
    assert!(rows.iter().all(|r| {
        r["path"]
            .as_str()
            .unwrap()
            .starts_with("member/tests/databases")
            || r["path"] == "member/tests/migrations.rs"
    }));
}

#[test]
fn staged_test_attributes_reasons_and_scoped_exemptions_are_independent() {
    let project = Fixture::from_project("review");
    project.stage(&[OPS, MIGRATIONS]);
    project.write(
        OPS,
        "// boring:reason[96] Separate fixture database.\n#[test] fn shared() {}",
    );
    assert!(project.check_json(&["--rule", "96", OPS], 0).is_empty());
    // The working tree lock cannot explain tests in the index until staged.
    for (scope, path) in [("--file", OPS), ("--directory", "tests/migrations")] {
        let output = project.run(
            "exempt",
            &[
                "96",
                scope,
                path,
                "--reason",
                "The harness gives each test its own disposable database.",
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = ["--rule", "96", "--staged"];
    let rows = project.check_json(&args, 1);
    assert_eq!(rows.len(), 5);
    project.stage(&["boring.lock"]);
    let exempt = project.check_json(&args, 0);
    assert_eq!(Fixture::sites(&rows), Fixture::sites(&exempt));
    assert!(exempt.iter().all(|r| r["severity"] == "exempt"));
}
