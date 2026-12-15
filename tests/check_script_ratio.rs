mod test_support_for_cli;

use serde_json::Value;
use std::process::Command;
use test_support_for_cli::Fixture;

#[test]
fn only_tracked_script_code_contributes_to_the_configurable_ratio() {
    let fixture = Fixture::new("tracked-script-share");
    fixture.write("build.sh", "#!/bin/sh\n# reason\n\necho one\necho two\n");
    fixture.write("runner", "#!/usr/bin/env bash\necho three\n");
    fixture.write("build.py", "print('one')\nprint('two')\n\n# reason\n");
    fixture.write("deleted.sh", "echo deleted\n");
    fixture.write("untracked.py", "pass\n".repeat(100));
    assert!(
        Command::new("git")
            .current_dir(&fixture.0)
            .args(["add", "--", "build.sh", "runner", "build.py", "deleted.sh"])
            .status()
            .unwrap()
            .success()
    );
    std::fs::remove_file(fixture.0.join("deleted.sh")).unwrap();

    let warning = fixture.run("check", &["--rule", "30", "--format", "json"]);
    assert_eq!(warning.status.code(), Some(1), "{warning:?}");
    let rows: Vec<Value> = serde_json::from_slice(&warning.stdout).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["rule_number"], 30);
    let cause = rows[0]["cause"].as_str().unwrap();
    assert!(cause.contains("3 of 5 script lines (60.0%, maximum 50%)"));
    assert!(cause.contains("Python has 2"));

    fixture.write("boring.json", r#"{"max_shell_percent":60}"#);
    let accepted = fixture.run("check", &["--config", "boring.json", "--rule", "30"]);
    assert_eq!(accepted.status.code(), Some(0), "{accepted:?}");
    assert!(
        String::from_utf8_lossy(&accepted.stdout)
            .contains("[30] Shell share of tracked scripts ok")
    );

    let overridden = fixture.run(
        "check",
        &[
            "--config",
            "boring.json",
            "--rule",
            "30",
            "--max-shell-percent",
            "59",
        ],
    );
    assert_eq!(overridden.status.code(), Some(1), "{overridden:?}");

    let invalid = fixture.run("check", &["--rule", "30", "--max-shell-percent", "101"]);
    assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
}
