mod test_support_for_cli;

use serde_json::Value;
use std::fs;
use std::process::Command;
use test_support_for_cli::Fixture;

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
    let output = fixture.run("check", &["--rule", rules, "--format", "json"]);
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
    let fixture = Fixture::from_project("env-split-string-unset-shell-environment");
    track_project(&fixture);
    let rows = check(&fixture, "30");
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
    let fixture = Fixture::from_project("static-python-options-versus-code-and-module-arguments");
    track_project(&fixture);
    assert!(check(&fixture, "32,33").is_empty());
}

#[test]
fn env_chdir_does_not_satisfy_the_root_script_call() {
    let fixture = Fixture::from_project("env-chdir-does-not-alias-a-root-script");
    track_project(&fixture);
    let rows = check(&fixture, "33");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["path"], "check.py");
}

#[test]
fn assignments_in_match_cases_belong_to_the_enclosing_scope() {
    let fixture = Fixture::from_project("variable-annotations-in-match-case-bodies");
    let rows = check(&fixture, "31");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["line"], 6);
}

#[test]
fn selecting_only_variable_annotations_preserves_workflow_and_hook_discovery() {
    let fixture = Fixture::from_project("engineering-scripts-outside-scripts-directory");
    track_project(&fixture);
    let rows = check(&fixture, "31");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["path"], "build.py");
    assert_eq!(rows[1]["path"], "format.py");
    assert!(rows.iter().all(|row| row["rule_number"] == 31));
}

#[test]
fn workflow_default_shell_and_local_overrides_control_which_steps_are_shell_commands() {
    let fixture = Fixture::from_project("workflow-shell-defaults-and-overrides");
    track_project(&fixture);
    let rows = check(&fixture, "32,33");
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

    let fixture = Fixture::from_project("equal-direct-script-paths");
    fs::set_permissions(
        fixture.path().join("scripts/check.py"),
        fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    track_project(&fixture);
    assert!(check(&fixture, "32,33").is_empty());
}

#[test]
#[ignore = "requires Ruff"]
fn selected_ruff_probes_reach_workflow_scripts_and_keep_json_with_project_fix_settings() {
    let fixture = Fixture::from_project("ruff-probes-follow-ci-and-disable-auto-fixes");
    track_project(&fixture);
    let ruff = std::env::var_os("BORING_LINTER_TEST_RUFF").unwrap_or_else(|| "ruff".into());
    for setting in ["fix", "fix-only"] {
        fixture.write(
            "ruff.toml",
            format!("{setting} = true\n[lint]\nselect = ['ANN', 'SIM115']\nignore = ['ANN003']\n"),
        );
        let output = test_support_for_cli::cli()
            .current_dir(fixture.path())
            .env("BORING_LINTER_CHECK_RUFF", &ruff)
            .args([
                "check",
                "--rule",
                "34,35,36,37,38,39,40,41,42,43",
                "--format",
                "json",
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
