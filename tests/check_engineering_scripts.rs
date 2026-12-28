pub mod cli;

use cli::Fixture;
use serde_json::Value;
use std::process::Command;

const CASE_ENGINEERING_REUSE_DIRECTIONS: &str = "engineering-reuse-directions";
const CASE_ENGINEERING_RUFF_POLICY: &str = "engineering-ruff-policy";
const CASE_ENGINEERING_VARIABLE_ANNOTATIONS: &str = "engineering-variable-annotations";
const RULES_32_33: &str = "32,33";
const RULES_34_35_36_37_38_39_40_41_42_43: &str = "34,35,36,37,38,39,40,41,42,43";
const RULE_31: &str = "31";

#[test]
fn simple_variable_declarations_are_checked_in_each_scope() {
    let fixture = Fixture::from_project(CASE_ENGINEERING_VARIABLE_ANNOTATIONS);
    let findings = fixture.check_json(&[cli::RULE_FLAG, RULE_31], cli::FINDINGS);
    assert_eq!(
        findings
            .iter()
            .map(|row| row["line"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [4, 8]
    );
}

#[test]
fn reuse_reports_each_direction_and_exempts_only_one_script() {
    let fixture = Fixture::from_project(CASE_ENGINEERING_REUSE_DIRECTIONS);
    assert!(
        Command::new("git")
            .current_dir(fixture.path())
            .args(["add", "."])
            .status()
            .unwrap()
            .success()
    );
    let rows = fixture.check_json(&[cli::RULE_FLAG, RULES_32_33], cli::FINDINGS);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["path"], "scripts/hook.py");
    assert_eq!(rows[0]["rule_number"], 33);
    assert_eq!(rows[1]["path"], "scripts/publish.py");
    assert_eq!(rows[1]["rule_number"], 32);
    assert!(
        fixture
            .run(
                "exempt",
                &[
                    "32",
                    "--file",
                    "scripts/publish.py",
                    "--reason",
                    "Publishing runs only in CI."
                ]
            )
            .status
            .success()
    );
    let rows = fixture.check_json(&[cli::RULE_FLAG, RULES_32_33], cli::FINDINGS);
    assert_eq!(rows[0]["severity"], "review");
    assert_eq!(rows[1]["severity"], "exempt");
}

#[test]
#[ignore = "requires Ruff"]
fn ruff_probes_use_project_defaults_and_can_be_exempted_individually() {
    let fixture = Fixture::from_project(CASE_ENGINEERING_RUFF_POLICY);
    let ruff = std::env::var_os(cli::TEST_RUFF_ENV).unwrap_or_else(|| cli::RUFF.into());
    let run = || {
        // Use the same Ruff executable before and after recording individual exemptions.
        let output = cli::command()
            .current_dir(fixture.path())
            .env(cli::CHECK_RUFF_ENV, &ruff)
            .args([
                cli::CHECK,
                cli::RULE_FLAG,
                RULES_34_35_36_37_38_39_40_41_42_43,
                cli::FORMAT_FLAG,
                cli::JSON,
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        serde_json::from_slice::<Vec<Value>>(&output.stdout).unwrap()
    };
    let rows = run();
    assert_eq!(
        rows.iter()
            .map(|row| row["rule_number"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [40, 43]
    );
    assert!(
        fixture
            .run(
                "exempt",
                &[
                    "43",
                    "--file",
                    "scripts/build.py",
                    "--reason",
                    "The script only works with in-memory values."
                ]
            )
            .status
            .success()
    );
    let rows = run();
    assert_eq!(rows[0]["severity"], "review");
    assert_eq!(rows[1]["severity"], "exempt");
}

#[cfg(unix)]
#[test]
fn success_with_findings_is_a_tool_failure() {
    use std::os::unix::fs::PermissionsExt;
    const CASE: &str = "contradictory-ruff-status";
    const RULE: &str = "34";
    let fixture = Fixture::from_project(CASE);
    let ruff = fixture.path().join(cli::RUFF);
    std::fs::set_permissions(&ruff, std::fs::Permissions::from_mode(cli::EXECUTABLE_MODE)).unwrap();
    let output = cli::command()
        .current_dir(fixture.path())
        .env(cli::CHECK_RUFF_ENV, &ruff)
        .args([
            cli::CHECK,
            cli::RULE_FLAG,
            RULE,
            cli::FORMAT_FLAG,
            cli::JSON,
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("Ruff exit status and JSON findings disagree")
    );
}

const HOOK_POLICY: &str = r#"{"skip_directories":[".githooks"]}"#;
const HOOK_PATH: &str = ".githooks/pre-commit";
const CONFIG_PATH: &str = "boring-linter.json";
const STAGE_ALL: &[&str] = &["."];
const INVALID_UTF8: &[u8] = &[0xff];

#[test]
fn skipped_hook_is_neither_decoded_nor_evidence_of_reuse() {
    let fixture = Fixture::from_project(CASE_ENGINEERING_REUSE_DIRECTIONS);
    fixture.create(CONFIG_PATH, HOOK_POLICY);
    fixture.revise(HOOK_PATH, INVALID_UTF8);
    fixture.stage(STAGE_ALL);
    let rows = fixture.check_json(&[cli::RULE_FLAG, RULES_32_33], cli::FINDINGS);
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row["rule_number"] == 32));
    assert!(rows.iter().any(|row| row["path"] == "scripts/shared.py"));
}
