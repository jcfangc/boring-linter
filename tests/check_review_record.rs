mod lab_for_cli;

use std::process::Command;

use lab_for_cli::Fixture;
use serde_json::{Value, json};

fn git(fixture: &Fixture, args: &[&str]) {
    let output = Command::new("git")
        .current_dir(&fixture.0)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{args:?}: {output:?}");
}

fn snapshot(fixture: &Fixture) -> Value {
    let output = fixture.run("review-snapshot", &[]);
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn round(snapshot: &Value, verdict: &str) -> Value {
    json!({
        "reviewer": "local-reviewer",
        "model": "recorded-model",
        "reasoning_effort": "high",
        "snapshot": snapshot,
        "verdict": verdict
    })
}

fn record(rounds: Vec<Value>) -> Value {
    json!({
        "intent_and_scope": "Check one staged work unit",
        "completion": "Verified the implementation",
        "evidence": ["cargo test --test check_review_record"],
        "review": rounds
    })
}

#[test]
fn matches_review_to_index_and_actual_commit_but_rejects_staging_drift() {
    let fixture = Fixture::new("check-review-record-index-and-commit");
    fixture.write("file.txt", "reviewed");
    git(&fixture, &["add", "file.txt"]);
    fixture.write(
        "review.json",
        record(vec![round(&snapshot(&fixture), "PASS")]).to_string(),
    );

    let args = ["review.json", "--format", "json"];
    let passed = fixture.run("check-review-record", &args);
    assert!(passed.status.success(), "{passed:?}");
    assert_eq!(passed.stdout, b"[]\n");

    fixture.write("file.txt", "another change");
    git(&fixture, &["add", "file.txt"]);
    let drift = fixture.run("check-review-record", &args);
    assert_eq!(drift.status.code(), Some(1), "{drift:?}");
    let findings: Vec<Value> = serde_json::from_slice(&drift.stdout).unwrap();
    assert_eq!(findings[0]["rule"], "REVIEW_SNAPSHOT");

    fixture.write("file.txt", "reviewed");
    git(&fixture, &["add", "file.txt"]);
    git(&fixture, &["commit", "-m", "reviewed"]);
    let committed = fixture.run(
        "check-review-record",
        &["review.json", "--commit", "HEAD", "--format", "json"],
    );
    assert!(committed.status.success(), "{committed:?}");
}

#[test]
fn blocked_review_requires_resolution_evidence_for_each_finding_before_review() {
    let fixture = Fixture::new("refuse-unresolved-blocked-review-record");
    fixture.write("file.txt", "initial");
    git(&fixture, &["add", "file.txt"]);
    let mut blocked = round(&snapshot(&fixture), "BLOCK");
    blocked["findings"] = json!([{"id": "regression", "detail": "Incorrect behavior"}, {"id": "manual", "detail": "Ambiguous intent"}]);
    fixture.write("review.json", record(vec![blocked.clone()]).to_string());
    let args = ["review.json", "--format", "json"];
    let output = fixture.run("check-review-record", &args);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert!(
        findings
            .iter()
            .all(|finding| finding["rule"] == "REVIEW_BLOCKED")
    );

    fixture.write("file.txt", "revised");
    git(&fixture, &["add", "file.txt"]);
    let mut passed = round(&snapshot(&fixture), "PASS");
    fixture.write(
        "review.json",
        record(vec![blocked.clone(), passed.clone()]).to_string(),
    );
    let output = fixture.run("check-review-record", &args);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());

    passed["resolutions"] = json!([
        {"id":"regression","fix":"Correct the behavior","rationale":"Protect the invariant",
         "regression":{"kind":"automated","before":"test fails","after":"test passes"}},
        {"id":"manual","fix":"Document the intent","rationale":"Clarify ownership",
         "regression":{"kind":"manual","reason":"The wording needs human review."}}
    ]);
    fixture.write("review.json", record(vec![blocked, passed]).to_string());
    let output = fixture.run("check-review-record", &args);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn malformed_review_record_cannot_report_a_clean_verdict() {
    let fixture = Fixture::new("reject-incomplete-review-record");
    let mut pass = round(&snapshot(&fixture), "PASS");
    pass["findings"] = json!([{"id": "unresolved", "detail": "Should be BLOCK"}]);
    fixture.write("review.json", record(vec![pass]).to_string());
    let output = fixture.run("check-review-record", &["review.json", "--format", "json"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());
}

#[test]
fn finding_id_cannot_be_reused_after_it_is_resolved() {
    let fixture = Fixture::new("reject-reused-review-finding-id");
    let current = snapshot(&fixture);
    let mut first = round(&current, "BLOCK");
    first["findings"] = json!([{"id": "same", "detail": "First issue"}]);
    let mut second = round(&current, "BLOCK");
    second["findings"] = json!([{"id": "same", "detail": "Another issue"}]);
    second["resolutions"] = json!([
        {"id":"same","fix":"Fix issue","rationale":"Protect invariant",
         "regression":{"kind":"automated","before":"test fails","after":"test passes"}}
    ]);
    fixture.write("review.json", record(vec![first, second]).to_string());
    let output = fixture.run("check-review-record", &["review.json", "--format", "json"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Duplicate finding ID"));
}

#[test]
fn initial_snapshot_requires_explicit_null_base() {
    let fixture = Fixture::new("reject-review-snapshot-with-missing-base");
    let mut incomplete = snapshot(&fixture);
    assert!(
        incomplete
            .as_object_mut()
            .unwrap()
            .remove("base")
            .unwrap()
            .is_null()
    );
    fixture.write(
        "review.json",
        record(vec![round(&incomplete, "PASS")]).to_string(),
    );
    let output = fixture.run("check-review-record", &["review.json", "--format", "json"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing field"));
}
