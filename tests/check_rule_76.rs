mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn sqlx_workflow_has_an_independent_repository_reason() {
    let project = Fixture::from_project("sqlx-workflow-confirmation");
    let check = |status| {
        let output = project.run("check", &["--rule", "76", "--format", "json"]);
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0]["rule_number"], 76);
        rows[0].clone()
    };
    assert_eq!(check(1)["severity"], "review");
    let reason = "The development workflow regenerates and checks metadata against a disposable migrated database and tests offline compilation.";
    assert_eq!(
        project
            .run(
                "exempt",
                &["76", "--file", "src/lib.rs", "--reason", reason]
            )
            .status
            .code(),
        Some(2)
    );
    assert!(
        project
            .run("exempt", &["72", "--repository", "--reason", reason])
            .status
            .success()
    );
    assert_eq!(check(1)["severity"], "review");
    assert!(
        project
            .run("exempt", &["76", "--repository", "--reason", reason])
            .status
            .success()
    );
    assert_eq!(check(0)["exemption_reason"], reason);
}
