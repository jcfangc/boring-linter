mod lab_for_cli;

use std::fs;

use lab_for_cli::{Fixture, cli};
use serde_json::Value;

const COMMAND: &str = "check-review-workflow";
const RULE: &str = "REVIEWER_REQUIREMENTS";
const REASON: &str = "已将审查员要求写入 AGENTS.md";

#[test]
fn repository_reminder_persists_only_until_its_exemption_is_removed() {
    let fixture = Fixture::new("repository-review-reminder-and-exemption");
    let repository = fixture.0.clone();
    let args = ["--format", "json"];
    let warning = fixture.run(COMMAND, &args);
    assert_eq!(warning.status.code(), Some(1), "{warning:?}");
    let diagnostics: Vec<Value> = serde_json::from_slice(&warning.stdout).unwrap();
    assert_eq!(diagnostics[0]["rule"], RULE);
    assert_eq!(diagnostics[0]["severity"], "review");
    assert!(!repository.join("boring.lock").exists());

    let record = fixture.run(
        COMMAND,
        &["--exempt", RULE, "--reason", REASON, "--format", "json"],
    );
    assert_eq!(record.status.code(), Some(0), "{record:?}");
    let diagnostics: Vec<Value> = serde_json::from_slice(&record.stdout).unwrap();
    assert_eq!(diagnostics[0]["severity"], "exempt");
    assert_eq!(diagnostics[0]["exemption_reason"], REASON);

    fixture.write("AGENTS.md", "Reviewer requirements are recorded here.\n");
    let nested = repository.join("nested");
    fs::create_dir(&nested).unwrap();
    let next = cli()
        .current_dir(&nested)
        .args([COMMAND, "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(next.status.code(), Some(0), "{next:?}");
    assert_eq!(next.stdout, record.stdout);
    let human = fixture.run(COMMAND, &[]);
    assert!(String::from_utf8(human.stdout).unwrap().contains(REASON));

    fs::remove_file(repository.join("boring.lock")).unwrap();
    let reset = fixture.run(COMMAND, &args);
    assert_eq!(reset.status.code(), Some(1), "{reset:?}");
    assert_eq!(reset.stdout, warning.stdout);
    drop(fixture);
    assert!(!repository.exists());
}

#[test]
fn invalid_and_conflicting_exemptions_cannot_silence_the_reminder() {
    let fixture = Fixture::new("reject-invalid-and-conflicting-review-exemptions");
    for args in [
        vec!["--exempt", RULE],
        vec!["--exempt", RULE, "--reason", "  "],
        vec!["--exempt", RULE, "--reason", "\u{200b}"],
        vec!["--exempt", RULE, "--reason", "\u{2800}"],
        vec!["--exempt", RULE, "--reason", "\u{3164}"],
        vec!["--exempt", "UNKNOWN", "--reason", REASON],
    ] {
        let invalid = fixture.run(COMMAND, &args);
        assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
        assert!(!fixture.0.join("boring.lock").exists());
    }

    let args = ["--exempt", RULE, "--reason", REASON];
    assert!(fixture.run(COMMAND, &args).status.success());
    let path = fixture.0.join("boring.lock");
    let original = fs::read(&path).unwrap();
    assert!(fixture.run(COMMAND, &args).status.success());
    let conflict = fixture.run(COMMAND, &["--exempt", RULE, "--reason", "Different"]);
    assert_eq!(conflict.status.code(), Some(2), "{conflict:?}");
    assert_eq!(fs::read(path).unwrap(), original);

    for record in [
        r#"{"rule":"UNKNOWN","reason":"stale"}"#,
        r#"{"rule":"REVIEWER_REQUIREMENTS","reason":"⠀"}"#,
    ] {
        fixture.write("boring.lock", record);
        let invalid = fixture.run(COMMAND, &["--format", "json"]);
        assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
        assert!(invalid.stdout.is_empty());
    }
}
