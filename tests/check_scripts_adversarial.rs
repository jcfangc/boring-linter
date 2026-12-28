pub mod cli;

use cli::Fixture;
use serde_json::Value;
use std::fs;
use std::process::Command;

const CASE_ENGINEERING_SCRIPTS_OUTSIDE_SCRIPTS_DIRECTORY: &str =
    "engineering-scripts-outside-scripts-directory";
const CASE_ENV_CHDIR_DOES_NOT_ALIAS_A_ROOT_SCRIPT: &str = "env-chdir-does-not-alias-a-root-script";
const CASE_ENV_SPLIT_STRING_UNSET_SHELL_ENVIRONMENT: &str =
    "env-split-string-unset-shell-environment";
const CASE_EQUAL_DIRECT_SCRIPT_PATHS: &str = "equal-direct-script-paths";
const CASE_RUFF_PROBES_FOLLOW_CI_AND_DISABLE_AUTO_FIXES: &str =
    "ruff-probes-follow-ci-and-disable-auto-fixes";
const CASE_STATIC_PYTHON_OPTIONS_VERSUS_CODE_AND_MODULE_ARGUMENTS: &str =
    "static-python-options-versus-code-and-module-arguments";
const CASE_VARIABLE_ANNOTATIONS_IN_MATCH_CASE_BODIES: &str =
    "variable-annotations-in-match-case-bodies";
const CASE_WORKFLOW_SHELL_DEFAULTS_AND_OVERRIDES: &str = "workflow-shell-defaults-and-overrides";
const FIX: &str = "fix";
const FIX_ONLY: &str = "fix-only";
const RUFF_TOML: &str = "ruff.toml";
const RULES_32_33: &str = "32,33";
const RULES_34_35_36_37_38_39_40_41_42_43: &str = "34,35,36,37,38,39,40,41,42,43";
const RULE_30: &str = "30";
const RULE_31: &str = "31";
const RULE_33: &str = "33";
const SCRIPTS_CHECK_PY: &str = "scripts/check.py";

fn track_project(fixture: &Fixture) {
    assert!(
        Command::new("git")
            .current_dir(fixture.path())
            .args(["add", "."])
            .status()
            .unwrap()
            .success()
    );
}

fn check(fixture: &Fixture, rules: &str) -> Vec<Value> {
    let output = fixture.run(
        cli::CHECK,
        &[cli::RULE_FLAG, rules, cli::FORMAT_FLAG, cli::JSON],
    );
    let rows: Vec<Value> =
        serde_json::from_slice(&output.stdout).unwrap_or_else(|_| panic!("{output:?}"));
    assert_eq!(
        output.status.code(),
        Some(i32::from(!rows.is_empty())),
        "{output:?}"
    );
    rows
}

#[test]
fn env_split_string_with_unset_option_still_identifies_the_interpreter() {
    let fixture = Fixture::from_project(CASE_ENV_SPLIT_STRING_UNSET_SHELL_ENVIRONMENT);
    track_project(&fixture);
    let rows = check(&fixture, RULE_30);
    assert_eq!(rows.len(), 1);
    assert!(
        rows[0]["cause"]
            .as_str()
            .unwrap()
            .contains("5 of 6 script lines")
    );
}

#[test]
fn static_python_entry_points_accept_interpreter_options_but_skip_code_and_modules() {
    let fixture =
        Fixture::from_project(CASE_STATIC_PYTHON_OPTIONS_VERSUS_CODE_AND_MODULE_ARGUMENTS);
    track_project(&fixture);
    assert!(check(&fixture, "32,33").is_empty());
}

#[test]
fn env_chdir_does_not_satisfy_the_root_script_call() {
    let fixture = Fixture::from_project(CASE_ENV_CHDIR_DOES_NOT_ALIAS_A_ROOT_SCRIPT);
    track_project(&fixture);
    let rows = check(&fixture, RULE_33);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["path"], "check.py");
}

#[test]
fn assignments_in_match_cases_belong_to_the_enclosing_scope() {
    let fixture = Fixture::from_project(CASE_VARIABLE_ANNOTATIONS_IN_MATCH_CASE_BODIES);
    let rows = check(&fixture, RULE_31);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["line"], 6);
}

#[test]
fn selecting_only_variable_annotations_preserves_workflow_and_hook_discovery() {
    let fixture = Fixture::from_project(CASE_ENGINEERING_SCRIPTS_OUTSIDE_SCRIPTS_DIRECTORY);
    track_project(&fixture);
    let rows = check(&fixture, RULE_31);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["path"], "build.py");
    assert_eq!(rows[1]["path"], "format.py");
    assert!(rows.iter().all(|row| row["rule_number"] == 31));
}

#[test]
fn workflow_default_shell_and_local_overrides_control_which_steps_are_shell_commands() {
    let fixture = Fixture::from_project(CASE_WORKFLOW_SHELL_DEFAULTS_AND_OVERRIDES);
    track_project(&fixture);
    let rows = check(&fixture, RULES_32_33);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["path"], "build.py");
    assert_eq!(rows[0]["rule_number"], 32);
    assert_eq!(rows[1]["path"], "hook.py");
    assert_eq!(rows[1]["rule_number"], 33);
}

#[cfg(unix)]
#[test]
fn directly_executed_relative_paths_match_with_or_without_dot_slash() {
    use std::os::unix::fs::PermissionsExt;

    // Run the same relative entry point through both automation paths.
    let fixture = Fixture::from_project(CASE_EQUAL_DIRECT_SCRIPT_PATHS);
    fs::set_permissions(
        fixture.path().join(SCRIPTS_CHECK_PY),
        fs::Permissions::from_mode(cli::EXECUTABLE_MODE),
    )
    .unwrap();
    track_project(&fixture);
    assert!(check(&fixture, "32,33").is_empty());
}

#[test]
#[ignore = "requires Ruff"]
fn selected_ruff_probes_reach_workflow_scripts_and_keep_json_with_project_fix_settings() {
    let ruff = std::env::var_os(cli::TEST_RUFF_ENV).unwrap_or_else(|| cli::RUFF.into());
    // Neither automatic fix mode may hide a missing Ruff diagnostic.
    for setting in [FIX, FIX_ONLY] {
        // Configure just one fix mode per isolated probe.
        let fixture = Fixture::from_project(CASE_RUFF_PROBES_FOLLOW_CI_AND_DISABLE_AUTO_FIXES);
        track_project(&fixture);
        fixture.create(
            RUFF_TOML,
            format!("{setting} = true\n[lint]\nselect = ['ANN', 'SIM115']\nignore = ['ANN003']\n"),
        );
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
        assert_eq!(output.status.code(), Some(1), "{setting}: {output:?}");
        let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["path"], "build.py");
        assert_eq!(rows[0]["rule_number"], 36);
    }
}
