const CHECKED_RULE: u64 = 96;
pub mod cli;

use cli::Fixture;

const CASE_ISOLATED: &str = "isolated";
const CASE_REVIEW: &str = "review";
const CASE_SUITE_ROOTS: &str = "suite-roots";
const EXPLAINED_POOL_EXCEPTION: &str =
    "// boring:reason[96] Separate fixture database.\n#[test] fn shared() {}";
const MEMBER_SRC_DATABASES_RS: &str = "member/src/databases.rs";
const MEMBER_TESTS_DATABASES_EXTRA_FOO_RS: &str = "member/tests/databases_extra/foo.rs";
const MEMBER_TESTS_DATABASES_MUTATION_ITEMS_CONCURRENCY_TESTS_FOR_BUY_RS: &str =
    "member/tests/databases/mutation/items/concurrency_tests_for_buy.rs";
const MEMBER_TESTS_DATABASES_RS: &str = "member/tests/databases.rs";
const MEMBER_TESTS_DATABASE_HELPERS_RS: &str = "member/tests/database_helpers.rs";
const MEMBER_TESTS_MIGRATIONS_RS: &str = "member/tests/migrations.rs";
const MEMBER_TESTS_ORDINARY_RS: &str = "member/tests/ordinary.rs";
const REASON_THE_HARNESS_GIVES_EACH_TEST_ITS_OWN: &str =
    "The harness gives each test its own disposable database.";
const RULE_96: &str = "96";
const TESTS_MIGRATIONS: &str = "tests/migrations";
const TEST_FN_DEMO: &str = "#[test] fn demo() {}";

const OPS: &str = "tests/databases/main.rs";
const MIGRATIONS: &str = "tests/migrations/tests_for_all_migrations.rs";
const RULE: &[&str] = &["--rule", "96"];

#[test]
fn sqlx_automatic_database_parameters_pass_on_a_real_project() {
    let project = Fixture::from_project(CASE_ISOLATED);
    assert!(project.check_json(RULE, 0).is_empty());
}

#[test]
fn the_runtime_attribute_alone_does_not_request_a_database() {
    let project = Fixture::from_project(CASE_REVIEW);
    let rows = project.check_json(RULE, cli::FINDINGS);
    assert_eq!(
        Fixture::sites(&rows),
        [
            cli::site(96, 2),
            cli::site(96, 5),
            cli::site(96, 24),
            cli::site(96, 5),
            cli::site(96, 9)
        ],
        "{rows:#?}"
    );
    assert!(rows.iter().all(|row| row["rule"] == "SQLX_TEST_DATABASE"));
    // The default run must report exactly the same findings as explicit selection.
    project.assert_default_findings(&[], CHECKED_RULE, &rows);
}

#[test]
fn only_exact_suite_paths_in_a_workspace_are_checked() {
    let project = Fixture::empty(CASE_SUITE_ROOTS);
    // Match path components in workspace members and single-file integration targets.
    for path in [
        MEMBER_TESTS_DATABASES_RS,
        MEMBER_TESTS_MIGRATIONS_RS,
        MEMBER_TESTS_DATABASES_MUTATION_ITEMS_CONCURRENCY_TESTS_FOR_BUY_RS,
        MEMBER_SRC_DATABASES_RS,
        MEMBER_TESTS_DATABASE_HELPERS_RS,
        MEMBER_TESTS_DATABASES_EXTRA_FOO_RS,
        MEMBER_TESTS_ORDINARY_RS,
    ] {
        // Create each candidate at its actual Cargo-relative path before checking ownership.
        std::fs::create_dir_all(project.path().join(path).parent().unwrap()).unwrap();
        project.create(path, TEST_FN_DEMO);
    }
    let rows = project.check_json(RULE, cli::FINDINGS);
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
    let project = Fixture::from_project(CASE_REVIEW);
    project.stage(&[OPS, MIGRATIONS]);
    project.revise(OPS, EXPLAINED_POOL_EXCEPTION);
    assert!(project.check_json(&["--rule", "96", OPS], 0).is_empty());
    // The working tree lock cannot explain tests in the index until staged.
    // Exercise each scope with its own path so a swapped selector cannot pass.
    for cli::Scope { flag: scope, path } in [
        cli::Scope {
            flag: cli::FILE_FLAG,
            path: OPS,
        },
        cli::Scope {
            flag: cli::DIRECTORY_FLAG,
            path: TESTS_MIGRATIONS,
        },
    ] {
        // Check that each isolation decision stays within the selected test scope.
        let output = project.run(
            cli::EXEMPT,
            &[
                RULE_96,
                scope,
                path,
                cli::REASON_FLAG,
                REASON_THE_HARNESS_GIVES_EACH_TEST_ITS_OWN,
            ],
        );
        assert!(output.status.success(), "{output:?}");
    }
    let args = [cli::RULE_FLAG, RULE_96, cli::STAGED_FLAG];
    let rows = project.check_json(&args, cli::FINDINGS);
    assert_eq!(rows.len(), 5);
    project.stage(&[cli::LOCK_FILE]);
    let exempt = project.check_json(&args, cli::SUCCESS);
    assert_eq!(Fixture::sites(&rows), Fixture::sites(&exempt));
    assert!(exempt.iter().all(|r| r["severity"] == "exempt"));
}
