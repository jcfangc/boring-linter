pub mod cli;

use cli::Fixture;
use serde_json::Value;
use std::process::Command;

const ABOVE_MAX_PERCENT: &str = "101";
const BORING_JSON: &str = "boring.json";
const CASE_TRACKED_SCRIPT_SHARE: &str = "tracked-script-share";
const DELETED_SH: &str = "deleted.sh";
const EMPTY_PYTHON: &str = "pass\n";
const MAX_SHELL_PERCENT_60: &str = r#"{"max_shell_percent":60}"#;
const RULE_30: &str = "30";
const RULE_59: &str = "59";
const UNTRACKED_PY: &str = "untracked.py";

const UNTRACKED_LINES: usize = 100;

#[test]
fn only_tracked_script_code_contributes_to_the_configurable_ratio() {
    let fixture = Fixture::from_project(CASE_TRACKED_SCRIPT_SHARE);
    fixture.create(UNTRACKED_PY, EMPTY_PYTHON.repeat(UNTRACKED_LINES));
    assert!(
        Command::new("git")
            .current_dir(fixture.path())
            .args(["add", "--", "build.sh", "runner", "build.py", "deleted.sh"])
            .status()
            .unwrap()
            .success()
    );
    std::fs::remove_file(fixture.path().join(DELETED_SH)).unwrap();

    // Establish the default threshold using tracked scripts only.
    let warning = fixture.run(
        cli::CHECK,
        &[cli::RULE_FLAG, RULE_30, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(warning.status.code(), Some(1), "{warning:?}");
    let rows: Vec<Value> = serde_json::from_slice(&warning.stdout).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["rule_number"], 30);
    let cause = rows.first().unwrap()[cli::CAUSE_KEY].as_str().unwrap();
    assert!(cause.contains("3 of 5 script lines (60.0%, maximum 50%)"));
    assert!(cause.contains("Python has 2"));

    // A project threshold can explicitly permit this observed shell share.
    fixture.create(BORING_JSON, MAX_SHELL_PERCENT_60);
    let accepted = fixture.run(
        cli::CHECK,
        &[cli::CONFIG_FLAG, BORING_JSON, cli::RULE_FLAG, RULE_30],
    );
    assert_eq!(accepted.status.code(), Some(0), "{accepted:?}");
    assert!(
        String::from_utf8_lossy(&accepted.stdout)
            .contains("[30] Shell share of tracked scripts ok")
    );

    // A command-line threshold must override the project value.
    let overridden = fixture.run(
        cli::CHECK,
        &[
            cli::CONFIG_FLAG,
            BORING_JSON,
            cli::RULE_FLAG,
            RULE_30,
            cli::MAX_SHELL_PERCENT_FLAG,
            RULE_59,
        ],
    );
    assert_eq!(overridden.status.code(), Some(1), "{overridden:?}");

    // Reject a threshold outside the percentage range before scanning.
    let invalid = fixture.run(
        cli::CHECK,
        &[
            cli::RULE_FLAG,
            RULE_30,
            cli::MAX_SHELL_PERCENT_FLAG,
            ABOVE_MAX_PERCENT,
        ],
    );
    assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
}
