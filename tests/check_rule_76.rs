pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_SQLX_WORKFLOW_CONFIRMATION: &str = "sqlx-workflow-confirmation";
const REASON_THE_DEVELOPMENT_WORKFLOW_REGENERATES_AND_CHECKS_METADATA: &str = "The development workflow regenerates and checks metadata against a disposable migrated database and tests offline compilation.";
const RULE_76: &str = "76";

#[test]
fn sqlx_workflow_has_an_independent_repository_reason() {
    let project = Fixture::from_project(CASE_SQLX_WORKFLOW_CONFIRMATION);
    let check = |status| {
        // Run the metadata workflow reminder independently of test runner setup.
        let output = project.run(
            cli::CHECK,
            &[cli::RULE_FLAG, RULE_76, cli::FORMAT_FLAG, cli::JSON],
        );
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(rows.len(), 1, "{rows:?}");
        assert_eq!(rows[0]["rule_number"], 76);
        rows.into_iter().next().unwrap()
    };
    assert_eq!(check(1)["severity"], "review");
    let reason = REASON_THE_DEVELOPMENT_WORKFLOW_REGENERATES_AND_CHECKS_METADATA;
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
