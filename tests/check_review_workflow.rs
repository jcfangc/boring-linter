pub mod cli;

use std::fs;

use cli::{Fixture, command};
use serde_json::Value;

const ABSTRACTION: &str = "Abstraction:";
const AGENTS_MD: &str = "AGENTS.md";
const ALGORITHM: &str = "Algorithm:";
const BLOCK: &str = "BLOCK";
const CASE_MIGRATE_LEGACY_REVIEWER_EXEMPTION_AND_RECORD_COMMIT_RULES: &str =
    "migrate-legacy-reviewer-exemption-and-record-commit-rules";
const CASE_RECONFIRM_EXEMPTION_AFTER_RULE_LITERAL_CHANGES: &str =
    "reconfirm-exemption-after-rule-literal-changes";
const CASE_REJECT_INVALID_AND_CONFLICTING_REVIEW_EXEMPTIONS: &str =
    "reject-invalid-and-conflicting-review-exemptions";
const CASE_REPOSITORY_REVIEW_REMINDER_AND_EXEMPTION: &str =
    "repository-review-reminder-and-exemption";
const COMMIT_MSG: &str = "commit-msg";
const DIFFERENT: &str = "Different";
const EXISTING_HOOK_CHECKS_ALL_FOUR_FIELDS: &str = "Existing hook checks all four fields";
const GIT_DIFF_CACHED: &str = "git diff --cached";
const INVARIANT: &str = "Invariant:";
const NESTED: &str = "nested";
const ORGANIZATION: &str = "Organization:";
const PASS: &str = "PASS";
const REVIEWER_CHECKS_THE_STAGED_DIFF: &str = "Reviewer checks the staged diff";
const REVIEWER_POLICY_RECORDED: &str = "Reviewer policy recorded";
const REVIEWER_REQUIREMENTS_ARE_RECORDED_HERE: &str = "Reviewer requirements are recorded here.\n";
const RULE_3: &str = "3";
const RULE_4: &str = "4";
const RULE_REVIEWER_REQUIREMENTS_REASON: &str = r#"{"rule":"REVIEWER_REQUIREMENTS","reason":"⠀"}"#;
const RULE_REVIEWER_REQUIREMENTS_REASON_REVIEWER_POLICY_RECORDED: &str =
    r#"{"rule":"REVIEWER_REQUIREMENTS","reason":"Reviewer policy recorded"}"#;
const RULE_UNKNOWN_REASON_STALE: &str = r#"{"rule":"UNKNOWN","reason":"stale"}"#;
const SHOULD_NOT_START_THE_REVIEW: &str = "should not start the review";
const UPDATED_HOOK_CONTRACT: &str = "Updated hook contract";
const ZERO_DIGIT: &str = "0";

const COMMAND: &str = "check-review-workflow";
const RULE: &str = "1";
const REASON: &str = "已将审查员要求写入 AGENTS.md";

// Each committed explanation must survive concurrent updates by the other reviewer.
struct Decision {
    rule: &'static str,
    reason: &'static str,
}
const DECISIONS: &[Decision] = &[
    Decision {
        rule: RULE,
        reason: REVIEWER_POLICY_RECORDED,
    },
    Decision {
        rule: RULE_3,
        reason: REVIEWER_CHECKS_THE_STAGED_DIFF,
    },
    Decision {
        rule: RULE_4,
        reason: EXISTING_HOOK_CHECKS_ALL_FOUR_FIELDS,
    },
];

const REVIEW_UNIT: u16 = 1;
const COMMIT_MESSAGE: u16 = 4;

#[test]
fn repository_reminder_persists_only_until_its_exemption_is_removed() {
    let fixture = Fixture::empty(CASE_REPOSITORY_REVIEW_REMINDER_AND_EXEMPTION);
    let repository = fixture.path().to_path_buf();
    let args = [cli::FORMAT_FLAG, cli::JSON];
    let warning = fixture.run(COMMAND, &args);
    assert_eq!(warning.status.code(), Some(1), "{warning:?}");
    let diagnostics: Vec<Value> = serde_json::from_slice(&warning.stdout).unwrap();
    assert_eq!(diagnostics[0]["rule_number"], 1);
    assert_eq!(diagnostics[0]["severity"], "review");
    assert!(!repository.join("boring.lock").exists());

    // The first explicit decision should persist and appear in the same invocation.
    let record = fixture.run(
        COMMAND,
        &[
            cli::EXEMPT_FLAG,
            RULE,
            cli::REASON_FLAG,
            REASON,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert_eq!(record.status.code(), Some(0), "{record:?}");
    let diagnostics: Vec<Value> = serde_json::from_slice(&record.stdout).unwrap();
    assert_eq!(diagnostics[0]["severity"], "exempt");
    assert_eq!(diagnostics[0]["exemption_reason"], REASON);

    // Running below the root must recover the same repository decision.
    fixture.create(AGENTS_MD, REVIEWER_REQUIREMENTS_ARE_RECORDED_HERE);
    let nested = repository.join(NESTED);
    fs::create_dir(&nested).unwrap();
    let next = command()
        .current_dir(&nested)
        .args([COMMAND, cli::FORMAT_FLAG, cli::JSON])
        .output()
        .unwrap();
    assert_eq!(next.status.code(), Some(0), "{next:?}");
    assert_eq!(next.stdout, record.stdout);
    let human = fixture.run(COMMAND, &[]);
    assert!(String::from_utf8(human.stdout).unwrap().contains(REASON));

    // Deleting the lock must restore the original warning even with guidance present.
    fs::remove_file(repository.join(cli::LOCK_FILE)).unwrap();
    let reset = fixture.run(COMMAND, &args);
    assert_eq!(reset.status.code(), Some(1), "{reset:?}");
    assert_eq!(reset.stdout, warning.stdout);
    drop(fixture);
    assert!(!repository.exists());
}

#[test]
fn invalid_and_conflicting_exemptions_cannot_silence_the_reminder() {
    let fixture = Fixture::empty(CASE_REJECT_INVALID_AND_CONFLICTING_REVIEW_EXEMPTIONS);
    const INVALID: &[&[&str]] = &[
        &["--exempt", RULE],
        &["--exempt", RULE, "--reason", "  "],
        &["--exempt", RULE, "--reason", "\u{200b}"],
        &["--exempt", RULE, "--reason", "\u{2800}"],
        &["--exempt", RULE, "--reason", "\u{3164}"],
        &["--exempt", "UNKNOWN", "--reason", REASON],
    ];
    // Blank Unicode characters must not substitute for a review explanation.
    for args in INVALID {
        // Invalid input must fail before creating the lock.
        let invalid = fixture.run(COMMAND, args);
        assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
        assert!(!fixture.path().join("boring.lock").exists());
    }

    // An identical decision is idempotent, while a conflicting reason must leave the lock intact.
    let args = [cli::EXEMPT_FLAG, RULE, cli::REASON_FLAG, REASON];
    assert!(fixture.run(COMMAND, &args).status.success());
    let path = fixture.path().join(cli::LOCK_FILE);
    let original = fs::read(&path).unwrap();
    assert!(fixture.run(COMMAND, &args).status.success());
    let conflict = fixture.run(
        COMMAND,
        &[cli::EXEMPT_FLAG, RULE, cli::REASON_FLAG, DIFFERENT],
    );
    assert_eq!(conflict.status.code(), Some(2), "{conflict:?}");
    assert_eq!(fs::read(path).unwrap(), original);

    // Reject unknown records and incomplete evidence before publishing any diagnostics.
    for record in [RULE_UNKNOWN_REASON_STALE, RULE_REVIEWER_REQUIREMENTS_REASON] {
        // Replace the entire lock to isolate each malformed record.
        fixture.revise(cli::LOCK_FILE, record);
        let invalid = fixture.run(COMMAND, cli::JSON_OUTPUT);
        assert_eq!(invalid.status.code(), Some(2), "{invalid:?}");
        assert!(invalid.stdout.is_empty());
    }
}

#[test]
fn commit_reminders_reconfirm_legacy_exemption_and_require_separate_reasons() {
    let fixture = Fixture::empty(CASE_MIGRATE_LEGACY_REVIEWER_EXEMPTION_AND_RECORD_COMMIT_RULES);
    let repository = fixture.path().to_path_buf();
    fixture.create(
        cli::LOCK_FILE,
        RULE_REVIEWER_REQUIREMENTS_REASON_REVIEWER_POLICY_RECORDED,
    );
    let previous = fs::read(repository.join(cli::LOCK_FILE)).unwrap();
    let stale = fixture.run(COMMAND, cli::JSON_OUTPUT);
    assert_eq!(stale.status.code(), Some(1), "{stale:?}");
    let rows: Vec<Value> = serde_json::from_slice(&stale.stdout).unwrap();
    assert!(rows[0]["cause"].as_str().unwrap().contains("rule changed"));
    assert_eq!(fs::read(repository.join("boring.lock")).unwrap(), previous);
    let recorded = fixture.run(
        COMMAND,
        &[
            cli::EXEMPT_FLAG,
            RULE,
            cli::REASON_FLAG,
            REVIEWER_POLICY_RECORDED,
            cli::FINGERPRINT_FLAG,
            &fixture.fingerprint(REVIEW_UNIT, &[cli::REPOSITORY_FLAG]),
        ],
    );
    assert!(recorded.status.success(), "{recorded:?}");

    // Pair each reminder with the exact instructions it must present to the reviewer.
    struct Reminder {
        rule: &'static str,
        terms: &'static [&'static str],
    }
    const REMINDERS: &[Reminder] = &[
        Reminder {
            rule: RULE_3,
            terms: &[GIT_DIFF_CACHED, PASS, BLOCK, SHOULD_NOT_START_THE_REVIEW],
        },
        Reminder {
            rule: RULE_4,
            terms: &[COMMIT_MSG, ABSTRACTION, ALGORITHM, ORGANIZATION, INVARIANT],
        },
    ];
    let review = RULE_3;
    let message = RULE_4;
    // The legacy reviewer decision must not suppress either commit reminder.
    for &Reminder { rule, terms } in REMINDERS {
        // Check the human instructions the reviewer actually sees.
        let result = fixture.run(COMMAND, &[cli::RULE_FLAG, rule]);
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        let output = String::from_utf8(result.stdout).unwrap();
        assert!(output.contains(&format!("[rule {rule}]")));
        assert!(terms.iter().all(|term| output.contains(term)), "{output}");
    }

    // Start both writers before waiting so neither can rely on a serial launch order.
    let first = command()
        .current_dir(&repository)
        .args([
            COMMAND,
            cli::EXEMPT_FLAG,
            review,
            cli::REASON_FLAG,
            REVIEWER_CHECKS_THE_STAGED_DIFF,
        ])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let second = command()
        .current_dir(&repository)
        .args([
            COMMAND,
            cli::EXEMPT_FLAG,
            message,
            cli::REASON_FLAG,
            EXISTING_HOOK_CHECKS_ALL_FOUR_FIELDS,
        ])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();
    assert!(first.wait_with_output().unwrap().status.success());
    assert!(second.wait_with_output().unwrap().status.success());
    // Keep each explanation tied to the rule it was written for.
    for &Decision { rule, reason } in DECISIONS {
        // Read each decision independently to catch lost updates or swapped reasons.
        let result = fixture.run(
            COMMAND,
            &[cli::RULE_FLAG, rule, cli::FORMAT_FLAG, cli::JSON],
        );
        assert!(result.status.success(), "{result:?}");
        let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(findings[0]["exemption_reason"], reason);
    }
    fs::remove_file(repository.join(cli::LOCK_FILE)).unwrap();
    // Removing the shared lock should reactivate all three decisions.
    for rule in [RULE, review, message] {
        // Request just this rule to avoid another warning masking a missing reminder.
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
    let fixture = Fixture::empty(CASE_RECONFIRM_EXEMPTION_AFTER_RULE_LITERAL_CHANGES);
    let rule = RULE_4;
    let old_fingerprint = ZERO_DIGIT.repeat(cli::SHA256_HEX_LENGTH);
    fixture.create(
        cli::LOCK_FILE,
        serde_json::json!([
            {"rule": "COMMIT_MESSAGE_REQUIREMENTS", "fingerprint": old_fingerprint, "reason": "Previous hook contract"}
        ])
        .to_string(),
    );
    let before = fs::read(fixture.path().join(cli::LOCK_FILE)).unwrap();
    let result = fixture.run(
        COMMAND,
        &[cli::RULE_FLAG, rule, cli::FORMAT_FLAG, cli::JSON],
    );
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

    // Renew only after obtaining the fingerprint for the changed requirement.
    let result = fixture.run(
        COMMAND,
        &[
            cli::EXEMPT_FLAG,
            rule,
            cli::REASON_FLAG,
            UPDATED_HOOK_CONTRACT,
            cli::FINGERPRINT_FLAG,
            &fixture.fingerprint(COMMIT_MESSAGE, &[cli::REPOSITORY_FLAG]),
        ],
    );
    assert!(result.status.success(), "{result:?}");
    let saved = fs::read(fixture.path().join(cli::LOCK_FILE)).unwrap();
    let records: Vec<Value> = serde_json::from_slice(&saved).unwrap();
    assert_eq!(records[0]["number"], 4);
    assert_ne!(records[0]["fingerprint"], old_fingerprint);
    assert_eq!(records[0]["reason"], "Updated hook contract");
    assert!(fixture.run(COMMAND, &["--rule", rule]).status.success());
}
