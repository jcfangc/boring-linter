pub mod cli;

use cli::Fixture;

const CASE_PYTEST_DELEGATION: &str = "pytest-delegation";
const CASE_PYTHON_PROPERTY_TEST_DECISION: &str = "python-property-test-decision";
const PYTHON3: &str = "python3";
const REASON_PARAMETERIZED_CASES_COVER_THE_CURRENT_INVARIANT: &str =
    "Parameterized cases cover the current invariant.";
const RULE_28: &str = "28";
const RULE_29: &str = "29";

#[test]
fn property_test_decision_is_repository_scoped_and_persists() {
    let fixture = Fixture::from_project(CASE_PYTHON_PROPERTY_TEST_DECISION);
    let check = |status| {
        // Require exactly one reminder before and after repository confirmation.
        let diagnostics = fixture.check_json(&[cli::RULE_FLAG, RULE_28], status);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0]["rule_number"], 28);
        diagnostics.into_iter().next().unwrap()
    };
    check(cli::FINDINGS);
    let reason = REASON_PARAMETERIZED_CASES_COVER_THE_CURRENT_INVARIANT;
    assert!(
        fixture
            .run("exempt", &["28", "--repository", "--reason", reason])
            .status
            .success()
    );
    let finding = check(cli::SUCCESS);
    assert_eq!(finding["exemption_reason"], reason);
    assert!(
        !fixture
            .run("exempt", &["29", "--repository", "--reason", reason])
            .status
            .success()
    );
}

#[cfg(unix)]
#[test]
fn pytest_execution_failure_keeps_runner_output() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::from_project(CASE_PYTEST_DELEGATION);
    let python = fixture.path().join(PYTHON3);
    std::fs::set_permissions(
        &python,
        std::fs::Permissions::from_mode(cli::EXECUTABLE_MODE),
    )
    .unwrap();
    let inherited = std::env::var_os(cli::PATH_ENV).unwrap();
    let paths =
        std::iter::once(fixture.path().to_path_buf()).chain(std::env::split_paths(&inherited));

    // Prepend the failing pytest stub without dropping the inherited executable search path.
    let output = cli::command()
        .current_dir(fixture.path())
        .env(cli::PATH_ENV, std::env::join_paths(paths).unwrap())
        .args([cli::CHECK, cli::RULE_FLAG, RULE_29])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("ModuleNotFoundError: hypothesis"));
}
