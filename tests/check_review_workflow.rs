mod test_support_for_cli;

use std::fs;

use serde_json::Value;
use test_support_for_cli::{Fixture, cli};

const COMMAND: &str = "check-review-workflow";
const RULE: &str = "1";
const REASON: &str = "已将审查员要求写入 AGENTS.md";

#[test]
fn repository_reminder_persists_only_until_its_exemption_is_removed() {
    let fixture = Fixture::empty("repository-review-reminder-and-exemption");
    let repository = fixture.path().to_path_buf();
    let args = ["--format", "json"];
    let warning = fixture.run(COMMAND, &args);
    assert_eq!(warning.status.code(), Some(1), "{warning:?}");
    let diagnostics: Vec<Value> = serde_json::from_slice(&warning.stdout).unwrap();
    assert_eq!(diagnostics[0]["rule_number"], 1);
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
    let fixture = Fixture::empty("reject-invalid-and-conflicting-review-exemptions");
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
        assert!(!fixture.path().join("boring.lock").exists());
    }

    let args = ["--exempt", RULE, "--reason", REASON];
    assert!(fixture.run(COMMAND, &args).status.success());
    let path = fixture.path().join("boring.lock");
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

#[test]
fn commit_reminders_reconfirm_legacy_exemption_and_require_separate_reasons() {
    let fixture = Fixture::empty("migrate-legacy-reviewer-exemption-and-record-commit-rules");
    let repository = fixture.path().to_path_buf();
    fixture.write(
        "boring.lock",
        r#"{"rule":"REVIEWER_REQUIREMENTS","reason":"Reviewer policy recorded"}"#,
    );
    let previous = fs::read(repository.join("boring.lock")).unwrap();
    let stale = fixture.run(COMMAND, &["--format", "json"]);
    assert_eq!(stale.status.code(), Some(1), "{stale:?}");
    let rows: Vec<Value> = serde_json::from_slice(&stale.stdout).unwrap();
    assert!(rows[0]["cause"].as_str().unwrap().contains("rule changed"));
    assert_eq!(fs::read(repository.join("boring.lock")).unwrap(), previous);
    let recorded = fixture.run(
        COMMAND,
        &["--exempt", RULE, "--reason", "Reviewer policy recorded"],
    );
    assert!(recorded.status.success(), "{recorded:?}");

    let review = "3";
    let message = "4";
    for rule in [review, message] {
        let result = fixture.run(COMMAND, &["--rule", rule]);
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        let output = String::from_utf8(result.stdout).unwrap();
        assert!(output.contains(&format!("[rule {rule}]")));
        if rule == message {
            for field in [
                "commit-msg",
                "Abstraction:",
                "Algorithm:",
                "Organization:",
                "Invariant:",
            ] {
                assert!(output.contains(field), "{output}");
            }
        } else {
            for term in [
                "git diff --cached",
                "PASS",
                "BLOCK",
                "should not start the review",
            ] {
                assert!(output.contains(term), "{output}");
            }
        }
    }

    let first = cli()
        .current_dir(&repository)
        .args([
            COMMAND,
            "--exempt",
            review,
            "--reason",
            "Reviewer checks the staged diff",
        ])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let second = cli()
        .current_dir(&repository)
        .args([
            COMMAND,
            "--exempt",
            message,
            "--reason",
            "Existing hook checks all four fields",
        ])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    assert!(first.wait_with_output().unwrap().status.success());
    assert!(second.wait_with_output().unwrap().status.success());
    for (rule, reason) in [
        (RULE, "Reviewer policy recorded"),
        (review, "Reviewer checks the staged diff"),
        (message, "Existing hook checks all four fields"),
    ] {
        let result = fixture.run(COMMAND, &["--rule", rule, "--format", "json"]);
        assert!(result.status.success(), "{result:?}");
        let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(findings[0]["exemption_reason"], reason);
    }
    fs::remove_file(repository.join("boring.lock")).unwrap();
    for rule in [RULE, review, message] {
        assert_eq!(
            fixture.run(COMMAND, &["--rule", rule]).status.code(),
            Some(1)
        );
    }
    drop(fixture);
    assert!(!repository.exists());
}

#[test]
fn changed_rule_requires_a_new_exemption_even_with_the_same_alias() {
    let fixture = Fixture::empty("reconfirm-exemption-after-rule-literal-changes");
    let rule = "4";
    let old_fingerprint = "0".repeat(64);
    fixture.write(
        "boring.lock",
        serde_json::json!([
            {"rule": "COMMIT_MESSAGE_REQUIREMENTS", "fingerprint": old_fingerprint, "reason": "Previous hook contract"}
        ])
        .to_string(),
    );
    let before = fs::read(fixture.path().join("boring.lock")).unwrap();
    let result = fixture.run(COMMAND, &["--rule", rule, "--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert!(findings[0]["exemption_reason"].is_null());
    assert!(
        findings[0]["cause"]
            .as_str()
            .unwrap()
            .contains("rule changed")
    );
    assert_eq!(
        fs::read(fixture.path().join("boring.lock")).unwrap(),
        before
    );

    let result = fixture.run(
        COMMAND,
        &["--exempt", rule, "--reason", "Updated hook contract"],
    );
    assert!(result.status.success(), "{result:?}");
    let saved = fs::read(fixture.path().join("boring.lock")).unwrap();
    let records: Vec<Value> = serde_json::from_slice(&saved).unwrap();
    assert_eq!(records[0]["number"], 4);
    assert_ne!(records[0]["fingerprint"], old_fingerprint);
    assert_eq!(records[0]["reason"], "Updated hook contract");
    assert!(fixture.run(COMMAND, &["--rule", rule]).status.success());
}
