mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

#[test]
fn accepts_direct_and_transitive_required_jobs() {
    let fixture = Fixture::new("accept-direct-and-transitive-release-dependencies");
    fixture.write(
        "release.yml",
        concat!(
            "on: push\n",
            "jobs:\n",
            "  test: {}\n",
            "  migration: {}\n",
            "  pin:\n",
            "    needs: test\n",
            "  publish:\n",
            "    needs: [pin, migration]\n",
        ),
    );
    let result = fixture.run(
        "check-github-release-needs",
        &[
            "release.yml",
            "--release-job",
            "publish",
            "--requires",
            "test",
            "--requires",
            "migration",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn reports_declared_required_job_that_cannot_precede_release() {
    let fixture = Fixture::new("report-unconnected-required-release-job");
    fixture.write("release.yml", "jobs:\n  test: {}\n  publish: {}\n");
    let result = fixture.run(
        "check-github-release-needs",
        &[
            "release.yml",
            "--release-job",
            "publish",
            "--requires",
            "test",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "GITHUB_RELEASE_NEEDS");
    assert_eq!(findings[0]["path"], "release.yml");
}

#[test]
fn rejects_cyclic_workflow_without_emitting_partial_findings() {
    let fixture = Fixture::new("reject-cyclic-release-workflow");
    fixture.write(
        "release.yml",
        "jobs:\n  test:\n    needs: publish\n  publish:\n    needs: test\n",
    );
    let result = fixture.run(
        "check-github-release-needs",
        &[
            "release.yml",
            "--release-job",
            "publish",
            "--requires",
            "test",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(2), "{:?}", result);
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("contain a cycle"));
}

#[test]
fn reviews_failure_tolerance_only_in_selected_validation_jobs() {
    let fixture = Fixture::new("review-failure-tolerance-in-required-validation");
    fixture.write(
        "release.yml",
        concat!(
            "jobs:\n",
            "  test:\n",
            "    continue-on-error: true\n",
            "    steps:\n",
            "      - run: cargo test\n",
            "        continue-on-error: ${{ matrix.experimental }}\n",
            "      - run: cargo fmt --check\n",
            "        continue-on-error: false\n",
            "  optional:\n",
            "    continue-on-error: true\n",
            "  publish:\n",
            "    needs: [test, optional]\n",
        ),
    );
    let result = fixture.run(
        "check-github-release-needs",
        &[
            "release.yml",
            "--release-job",
            "publish",
            "--requires",
            "test",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert!(findings.iter().all(
        |item| item["rule"] == "GITHUB_RELEASE_FAILURE_POLICY" && item["severity"] == "review"
    ));
    assert!(findings[1]["cause"].as_str().unwrap().starts_with("Step 1"));
}

#[test]
fn reviews_release_condition_that_allows_failed_dependencies() {
    let fixture = Fixture::new("review-release-condition-that-allows-failed-dependencies");
    fixture.write(
        "release.yml",
        "jobs:\n  test: {}\n  publish:\n    needs: test\n    if: ${{ always() }}\n",
    );
    let result = fixture.run(
        "check-github-release-needs",
        &[
            "release.yml",
            "--release-job",
            "publish",
            "--requires",
            "test",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "GITHUB_RELEASE_FAILURE_POLICY");
}

#[test]
fn reviews_status_function_inside_compound_release_condition() {
    let fixture = Fixture::new("review-compound-release-condition-with-status-call");
    fixture.write(
        "release.yml",
        r#"
jobs:
  test: {}
  publish:
    needs: test
    if: ${{ !CANCELLED () && github.ref == 'refs/heads/main' }}
"#,
    );
    let result = fixture.run(
        "check-github-release-needs",
        &[
            "release.yml",
            "--release-job",
            "publish",
            "--requires",
            "test",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "GITHUB_RELEASE_FAILURE_POLICY");
}

#[test]
fn accepts_status_text_inside_quoted_release_condition() {
    let fixture = Fixture::new("ignore-status-text-inside-quoted-release-condition");
    fixture.write(
        "release.yml",
        r#"
jobs:
  test: {}
  publish:
    needs: test
    if: ${{ success() && inputs.message == 'it''s always()' }}
"#,
    );
    let result = fixture.run(
        "check-github-release-needs",
        &[
            "release.yml",
            "--release-job",
            "publish",
            "--requires",
            "test",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}
