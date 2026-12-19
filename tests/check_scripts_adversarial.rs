mod test_support_for_cli;

use serde_json::Value;
use std::fs;
use std::process::Command;
use test_support_for_cli::Fixture;

fn track_project(fixture: &Fixture) {
    assert!(
        Command::new("git")
            .current_dir(&fixture.0)
            .args(["add", "."])
            .status()
            .unwrap()
            .success()
    );
}

fn script_project(name: &str, ci: &str, hook: &str) -> Fixture {
    let fixture = Fixture::new(name);
    fs::create_dir_all(fixture.0.join(".github/workflows")).unwrap();
    fs::create_dir(fixture.0.join(".githooks")).unwrap();
    fixture.write(".githooks/pre-commit", format!("#!/bin/sh\n{hook}\n"));
    let commands = ci.replace('\n', "\n          ");
    fixture.write(
        ".github/workflows/check.yml",
        format!(
            "on: push\njobs:\n  check:\n    runs-on: ubuntu-latest\n    steps:\n      - run: |\n          {commands}\n"
        ),
    );
    fixture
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
    let fixture = Fixture::new("env-split-string-unset-shell-environment");
    fixture.write(
        "run",
        "#!/usr/bin/env -S -u BASH_ENV bash -e\necho first\necho second\n",
    );
    fixture.write("short", "#!/usr/bin/env -Sbash -e\necho third\n");
    fixture.write(
        "long",
        "#!/usr/bin/env --split-string=bash -e\necho fourth\n",
    );
    fixture.write("chdir", "#!/usr/bin/env -S -C / bash -e\necho fifth\n");
    fixture.write("control.py", "pass\n");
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
    let fixture = script_project(
        "static-python-options-versus-code-and-module-arguments",
        "python3 -- first.py
python3 -u second.py
python3.11 third.py
env python3 fourth.py
python3 -c 'pass' data.py
python3 -m py_compile data.py",
        "python3 first.py\npython3 second.py\npython3 third.py\npython3 fourth.py",
    );
    for file in ["first.py", "second.py", "third.py", "fourth.py", "data.py"] {
        fixture.write(file, "pass\n");
    }
    track_project(&fixture);
    assert!(check(&fixture, "32,33").is_empty());
}

#[test]
fn env_chdir_does_not_satisfy_the_root_script_call() {
    let fixture = script_project(
        "env-chdir-does-not-alias-a-root-script",
        "env --chdir=tools python3 check.py\nenv -Ctools python3 check.py",
        "python3 check.py",
    );
    fs::create_dir(fixture.0.join("tools")).unwrap();
    fixture.write("check.py", "pass\n");
    fixture.write("tools/check.py", "pass\n");
    track_project(&fixture);
    let rows = check(&fixture, "33");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["path"], "check.py");
}

#[test]
fn assignments_in_match_cases_belong_to_the_enclosing_scope() {
    let fixture = Fixture::new("variable-annotations-in-match-case-bodies");
    fs::create_dir(fixture.0.join("scripts")).unwrap();
    fixture.write(
        "scripts/dispatch.py",
        concat!(
            "def dispatch(mode: str) -> None:\n",
            "    count: int\n",
            "    match mode:\n",
            "        case 'copy':\n",
            "            count = 1\n",
            "            target = mode\n",
            "        case _:\n",
            "            count = 0\n",
            "            target = mode\n",
            "    target = mode.upper()\n",
        ),
    );
    let rows = check(&fixture, "31");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["line"], 6);
}

#[test]
fn selecting_only_variable_annotations_preserves_workflow_and_hook_discovery() {
    let fixture = script_project(
        "engineering-scripts-outside-scripts-directory",
        "python3 build.py",
        "python3 format.py",
    );
    for file in ["build.py", "format.py", "library.py"] {
        fixture.write(file, "name = __name__\n");
    }
    track_project(&fixture);
    let rows = check(&fixture, "31");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["path"], "build.py");
    assert_eq!(rows[1]["path"], "format.py");
    assert!(rows.iter().all(|row| row["rule_number"] == 31));
}

#[test]
fn workflow_default_shell_and_local_overrides_control_which_steps_are_shell_commands() {
    let fixture = Fixture::new("workflow-shell-defaults-and-overrides");
    fs::create_dir_all(fixture.0.join(".github/workflows")).unwrap();
    fs::create_dir(fixture.0.join(".githooks")).unwrap();
    fixture.write(
        ".github/workflows/check.yaml",
        r#"on: push
defaults:
  run:
    shell: python
jobs:
  example:
    runs-on: ubuntu-latest
    steps:
      - run: |
          print('''
          python3 hook.py
          ''')
      - shell: sh
        run: python3 build.py
  tooling:
    runs-on: ubuntu-latest
    defaults:
      run:
        shell: bash
    steps:
      - run: python3 shared.py
"#,
    );
    fixture.write(
        ".githooks/pre-commit",
        "python3 hook.py\npython3 shared.py\n",
    );
    for file in ["hook.py", "shared.py", "build.py"] {
        fixture.write(file, "pass\n");
    }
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

    let fixture = script_project(
        "equal-direct-script-paths",
        "scripts/check.py",
        "./scripts/check.py",
    );
    fs::create_dir(fixture.0.join("scripts")).unwrap();
    fixture.write("scripts/check.py", "#!/usr/bin/env python3\npass\n");
    fs::set_permissions(
        fixture.0.join("scripts/check.py"),
        fs::Permissions::from_mode(0o755),
    )
    .unwrap();
    track_project(&fixture);
    assert!(check(&fixture, "32,33").is_empty());
}

#[test]
#[ignore = "requires Ruff"]
fn selected_ruff_probes_reach_workflow_scripts_and_keep_json_with_project_fix_settings() {
    let fixture = script_project(
        "ruff-probes-follow-ci-and-disable-auto-fixes",
        "python3 build.py",
        "",
    );
    fixture.write("build.py", "pass\n");
    track_project(&fixture);
    let ruff = std::env::var_os("BORING_LINTER_TEST_RUFF").unwrap_or_else(|| "ruff".into());
    for setting in ["fix", "fix-only"] {
        fixture.write(
            "ruff.toml",
            format!("{setting} = true\n[lint]\nselect = ['ANN', 'SIM115']\nignore = ['ANN003']\n"),
        );
        let output = test_support_for_cli::cli()
            .current_dir(&fixture.0)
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
