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
        "jobs:\n  test:\n    needs: PUBLISH\n  publish:\n    needs: test\n",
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

#[test]
fn accepts_required_step_id_in_transitive_validation_job() {
    let fixture = Fixture::new("accept-required-step-in-transitive-validation-job");
    fixture.write(
        "release.yml",
        concat!(
            "jobs:\n",
            "  test:\n",
            "    steps:\n",
            "      - id: database-tests\n",
            "        run: cargo test\n",
            "  pin:\n",
            "    needs: test\n",
            "  publish:\n",
            "    needs: pin\n",
        ),
    );
    let result = fixture.run(
        "check-github-release-needs",
        &[
            "release.yml",
            "--release-job",
            "publish",
            "--requires-step",
            "test:database-tests",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn rejects_step_display_name_in_place_of_declared_id() {
    let fixture = Fixture::new("reject-display-name-without-required-workflow-step-id");
    fixture.write(
        "release.yml",
        concat!(
            "jobs:\n",
            "  test:\n",
            "    steps:\n",
            "      - name: database-tests\n",
            "        run: cargo test\n",
            "  publish:\n",
            "    needs: test\n",
        ),
    );
    let result = fixture.run(
        "check-github-release-needs",
        &[
            "release.yml",
            "--release-job",
            "publish",
            "--requires-step",
            "test:database-tests",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "GITHUB_RELEASE_STEP");
}

#[test]
fn reviews_status_override_on_transitive_validation_path() {
    let fixture = Fixture::new("review-status-override-on-transitive-release-path");
    fixture.write(
        "release.yml",
        concat!(
            "jobs:\n",
            "  test: {}\n",
            "  summarize:\n",
            "    needs: test\n",
            "    if: always()\n",
            "  telemetry:\n",
            "    if: always()\n",
            "  publish:\n",
            "    needs: [summarize, telemetry]\n",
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
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "GITHUB_RELEASE_FAILURE_POLICY");
    assert!(findings[0]["cause"].as_str().unwrap().contains("summarize"));
}

#[test]
fn classifies_conditions_on_required_release_steps() {
    let fixture = Fixture::new("required-release-step-conditions");
    for (condition, severity) in [
        ("", None),
        ("        if: true\n", None),
        ("        if: ${{ SuCcEsS( ) }}\n", None),
        ("        if: ${{ (success()) }}\n", None),
        ("        if: false\n", Some("error")),
        ("        if: ${{ ((FALSE)) }}\n", Some("error")),
        (
            "        if: ${{ (github.event_name == 'pull_request') }}\n",
            Some("review"),
        ),
    ] {
        fixture.write(
            "release.yml",
            format!(
                "jobs:\n  test:\n    steps:\n      - id: Database-Tests\n{condition}        run: cargo test\n      - id: optional-report\n        if: false\n        run: echo summary\n  publish:\n    needs: test\n"
            ),
        );
        let result = fixture.run(
            "check-github-release-needs",
            &[
                "release.yml",
                "--release-job",
                "publish",
                "--requires-step",
                "test:database-tests",
                "--format",
                "json",
            ],
        );
        assert_eq!(
            result.status.code(),
            Some(i32::from(severity.is_some())),
            "{condition}: {:?}",
            result.stderr
        );
        let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
        if let Some(severity) = severity {
            assert_eq!(findings.len(), 1, "{condition}: {findings:?}");
            assert_eq!(findings[0]["rule"], "GITHUB_RELEASE_STEP");
            assert_eq!(findings[0]["severity"], severity);
            assert!(
                findings[0]["cause"]
                    .as_str()
                    .unwrap()
                    .contains("database-tests")
            );
        } else {
            assert!(findings.is_empty(), "{condition}: {findings:?}");
        }
    }
}

#[test]
fn rejects_ambiguous_required_step_id() {
    let fixture = Fixture::new("duplicate-required-release-step");
    fixture.write(
        "release.yml",
        "jobs:\n  test:\n    steps:\n      - id: RUST-tests\n        run: echo old\n      - id: rust-tests\n        run: cargo test\n  publish:\n    needs: test\n",
    );
    let result = fixture.run(
        "check-github-release-needs",
        &[
            "release.yml",
            "--release-job",
            "publish",
            "--requires-step",
            "test:rust-tests",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "GITHUB_RELEASE_STEP");
    assert_eq!(findings[0]["severity"], "error");
    assert!(findings[0]["cause"].as_str().unwrap().contains("duplicate"));
}

#[test]
fn resolves_case_insensitive_workflow_job_ids_through_the_graph() {
    let fixture = Fixture::new("resolve-case-insensitive-workflow-job-ids");
    fixture.write(
        "release.yml",
        "jobs:\n  Test:\n    steps:\n      - id: Checks\n        run: cargo test\n  Gate:\n    needs: TEST\n  Publish:\n    needs: [gATE]\n",
    );
    let result = fixture.run(
        "check-github-release-needs",
        &[
            "release.yml",
            "--release-job",
            "pUbLiSh",
            "--requires",
            "teST",
            "--requires-step",
            "TEST:checks",
            "--format",
            "json",
        ],
    );
    assert_eq!(result.status.code(), Some(0), "{:?}", result.stderr);
    assert_eq!(result.stdout, b"[]\n");
}

#[test]
fn rejects_case_collisions_in_jobs_and_needs() {
    let fixture = Fixture::new("reject-ambiguous-workflow-job-ids");
    for (jobs, cause) in [
        (
            "  Test: {}\n  TEST: {}\n  publish:\n    needs: test\n",
            "Duplicate job ID",
        ),
        (
            "  test: {}\n  test: {}\n  publish:\n    needs: test\n",
            "Duplicate job ID",
        ),
        (
            "  Test: {}\n  publish:\n    needs: [test, TEST]\n",
            "repeats dependency",
        ),
    ] {
        fixture.write("release.yml", format!("jobs:\n{jobs}"));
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
        assert_eq!(result.status.code(), Some(2), "{:?}", result.stderr);
        assert!(result.stdout.is_empty());
        let error = String::from_utf8_lossy(&result.stderr);
        assert!(error.contains(cause), "{error}");
    }
}
