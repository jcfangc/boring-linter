mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::{Value, json};

const SHA: &str = "532738fe476fdbb59188d96af2502daf83a73204";

fn job(id: u64, name: &str, conclusion: &str, steps: Vec<Value>) -> Value {
    json!({
        "id": id, "run_id": 48938013458_u64, "head_sha": SHA, "name": name,
        "status": "completed", "conclusion": conclusion, "steps": steps,
    })
}

fn step(name: &str, conclusion: &str) -> Value {
    json!({"name":name, "status":"completed", "conclusion":conclusion})
}

fn check(fixture: &Fixture, requirements: &[&str]) -> std::process::Output {
    let mut args = vec![
        "jobs.json",
        "--run-id",
        "48938013458",
        "--head-sha",
        SHA,
        "--format",
        "json",
    ];
    args.extend(requirements);
    fixture.run("check-github-run", &args)
}

#[test]
fn accepts_complete_pages_and_requires_quoted_display_names() {
    let fixture = Fixture::new("github-run-check-complete-paginated-results");
    fixture.write(
        "jobs.json",
        json!([
            {"total_count":2, "jobs":[job(1, "Rust tests", "success", vec![step("Run tests: Linux", "success")])]},
            {"total_count":2, "jobs":[job(2, "- Python tests", "success", vec![step("- Collect tests", "success")])]}
        ])
        .to_string(),
    );
    let result = check(
        &fixture,
        &[
            "--requires-step",
            "Rust tests",
            "Run tests: Linux",
            "--requires-step",
            "- Python tests",
            "- Collect tests",
        ],
    );
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn successful_job_does_not_satisfy_a_skipped_step() {
    let fixture = Fixture::new("github-run-reject-skipped-required-step");
    fixture.write(
        "jobs.json",
        json!({"total_count":1, "jobs":[job(1, "validate", "success", vec![
            step("Run repository checks", "skipped"),
            step("Optional reporting", "success"),
        ])]})
        .to_string(),
    );
    let result = check(
        &fixture,
        &["--requires-step", "validate", "Run repository checks"],
    );
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "GITHUB_RUN_RESULT");
    assert!(findings[0]["cause"].as_str().unwrap().contains("skipped"));
}

#[test]
fn absent_duplicate_failed_or_incomplete_jobs_do_not_pass() {
    let fixture = Fixture::new("github-run-reject-unverified-required-jobs");
    let mut in_progress = job(2, "validate", "success", vec![]);
    in_progress["status"] = "in_progress".into();
    for entries in [
        vec![job(1, "unrelated", "success", vec![])],
        vec![
            job(1, "validate", "success", vec![]),
            job(2, "validate", "success", vec![]),
        ],
        vec![job(1, "validate", "failure", vec![])],
        vec![in_progress],
        vec![job(
            1,
            "validate",
            "success",
            vec![step("Check", "success"), step("Check", "success")],
        )],
    ] {
        fixture.write(
            "jobs.json",
            json!({"total_count": entries.len(), "jobs":entries}).to_string(),
        );
        let result = check(
            &fixture,
            &[
                "--requires",
                "validate",
                "--requires-step",
                "validate",
                "Check",
            ],
        );
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        assert!(!findings.is_empty());
        assert!(
            findings
                .iter()
                .all(|finding| finding["rule"] == "GITHUB_RUN_RESULT")
        );
    }
}

#[test]
fn rejects_truncated_duplicate_or_mixed_run_evidence() {
    let fixture = Fixture::new("github-run-reject-incomplete-or-mixed-payload");
    let correct = job(1, "validate", "success", vec![]);
    let mut wrong_run = job(2, "other", "success", vec![]);
    wrong_run["run_id"] = 1.into();
    let mut wrong_head = job(3, "other", "success", vec![]);
    wrong_head["head_sha"] = "0".repeat(40).into();
    for (payload, error) in [
        (
            json!({"total_count":2,"jobs":[correct]}),
            "Collect every page",
        ),
        (
            json!({"total_count":2,"jobs":[correct,correct]}),
            "Duplicate job ID",
        ),
        (
            json!({"total_count":2,"jobs":[correct,wrong_run]}),
            "expected workflow run ID",
        ),
        (
            json!({"total_count":2,"jobs":[correct,wrong_head]}),
            "expected workflow run ID",
        ),
    ] {
        fixture.write("jobs.json", payload.to_string());
        let result = check(&fixture, &["--requires", "validate"]);
        assert_eq!(result.status.code(), Some(2), "{result:?}");
        assert!(result.stdout.is_empty());
        assert!(String::from_utf8_lossy(&result.stderr).contains(error));
    }
}

#[test]
fn rejects_mixed_attempts_even_for_the_same_run_and_commit() {
    let fixture = Fixture::new("github-run-reject-mixed-attempt-evidence");
    let mut first = job(1, "validate", "success", vec![]);
    first["run_attempt"] = 1.into();
    let mut second = job(2, "publish", "success", vec![]);
    second["run_attempt"] = 2.into();
    fixture.write(
        "jobs.json",
        json!([
            {"total_count":2, "jobs":[first]},
            {"total_count":2, "jobs":[second]}
        ])
        .to_string(),
    );
    let result = check(
        &fixture,
        &["--requires", "validate", "--requires", "publish"],
    );
    assert_eq!(result.status.code(), Some(2), "{result:?}");
    assert!(result.stdout.is_empty());

    for (payload, status) in [
        (json!({"total_count":1, "jobs":[second]}), 0),
        (
            json!({"total_count":1, "jobs":[job(2, "publish", "success", vec![])]}),
            2,
        ),
        (json!({"total_count":1, "jobs":[first]}), 2),
    ] {
        fixture.write("jobs.json", payload.to_string());
        let result = check(&fixture, &["--requires", "publish", "--run-attempt", "2"]);
        assert_eq!(result.status.code(), Some(status), "{result:?}");
    }
}
