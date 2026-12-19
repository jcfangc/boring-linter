mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn property_test_decision_is_repository_scoped_and_persists() {
    let fixture = Fixture::from_project("python-property-test-decision");
    let check = || {
        let output = fixture.run("check", &["--rule", "28", "--format", "json"]);
        let diagnostics: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0]["rule_number"], 28);
        (output.status.code(), diagnostics[0].clone())
    };
    assert_eq!(check().0, Some(1));
    let reason = "Parameterized cases cover the current invariant.";
    assert!(
        fixture
            .run("exempt", &["28", "--repository", "--reason", reason])
            .status
            .success()
    );
    let (status, finding) = check();
    assert_eq!(status, Some(0));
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
    let fixture = Fixture::from_project("pytest-delegation");
    let python = fixture.path().join("python3");
    std::fs::set_permissions(&python, std::fs::Permissions::from_mode(0o755)).unwrap();
    let paths = std::iter::once(fixture.path().to_path_buf())
        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap()))
        .collect::<Vec<_>>();
    let output = test_support_for_cli::cli()
        .current_dir(fixture.path())
        .env("PATH", std::env::join_paths(paths).unwrap())
        .args(["check", "--rule", "29"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("ModuleNotFoundError: hypothesis"));
}
