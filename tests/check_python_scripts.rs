pub mod cli;

use cli::Fixture;
use serde_json::Value;

const DOT_RELATIVE_BUILD_PY: &str = "./build.py";
const BUILD_PY: &str = "build.py";
const CASE_ACCEPT_ANNOTATED_PYTHON_ENGINEERING_SCRIPT: &str =
    "accept-annotated-python-engineering-script";
const CASE_COALESCE_RUFF_PATH_ALIASES_ACROSS_BATCHES: &str =
    "coalesce-ruff-path-aliases-across-batches";
const CASE_REPORT_MISSING_SUBPROCESS_CHECK_WITH_ALIASED_IMPORT: &str =
    "report-missing-subprocess-check-with-aliased-import";
const CASE_REPORT_SCRIPT_ANNOTATIONS_WITH_PROJECT_SUPPRESSIONS: &str =
    "report-script-annotations-with-project-suppressions";
const CASE_REPORT_UNMANAGED_TEMPORARY_FILE_WITH_MANAGED_CONTROL: &str =
    "report-unmanaged-temporary-file-with-managed-control";
const EMPTY_PYTHON: &str = "pass\n";
const NESTED: &str = "nested";
const NESTED_BUILD_PY: &str = "nested/../build.py";
const LONG_STEM_FILLER: &str = "x";

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn accepts_explicit_annotations_in_engineering_script() {
    let fixture = Fixture::from_project(CASE_ACCEPT_ANNOTATED_PYTHON_ENGINEERING_SCRIPT);
    let output = run_ruff(&fixture);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn reports_missing_annotations_even_with_project_suppressions() {
    let fixture = Fixture::from_project(CASE_REPORT_SCRIPT_ANNOTATIONS_WITH_PROJECT_SUPPRESSIONS);
    let output = run_ruff(&fixture);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 4);
    // Check the contract of every missing annotation, including return types.
    for finding in findings {
        // Each item must be reported by the script annotation rule.
        assert_eq!(finding["rule"], "PYTHON_SCRIPT_ANNOTATIONS");
        assert_eq!(finding["path"], "build.py");
        assert_eq!(finding["line"], 2);
    }
}

fn run_ruff(fixture: &Fixture) -> std::process::Output {
    let ruff = std::env::var(cli::TEST_RUFF_ENV).unwrap_or_else(|_| cli::RUFF.into());
    fixture.run(
        cli::CHECK_PYTHON_SCRIPTS,
        &[cli::RUFF_FLAG, &ruff, cli::FORMAT_FLAG, cli::JSON, BUILD_PY],
    )
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn reports_missing_subprocess_check_with_aliased_import() {
    let fixture = Fixture::from_project(CASE_REPORT_MISSING_SUBPROCESS_CHECK_WITH_ALIASED_IMPORT);
    let output = run_ruff(&fixture);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "PYTHON_SCRIPT_SUBPROCESS_CHECK");
    assert_eq!(findings[0]["path"], "build.py");
    assert_eq!(findings[0]["line"], 4);
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn reports_unmanaged_temporary_file_but_accepts_context_manager() {
    let fixture = Fixture::from_project(CASE_REPORT_UNMANAGED_TEMPORARY_FILE_WITH_MANAGED_CONTROL);
    let output = run_ruff(&fixture);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "PYTHON_SCRIPT_RESOURCE_CONTEXT");
    assert_eq!(findings[0]["path"], "build.py");
    assert_eq!(findings[0]["line"], 6);
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn overlapping_script_paths_keep_single_invocation_diagnostics() {
    let fixture = Fixture::from_project(CASE_COALESCE_RUFF_PATH_ALIASES_ACROSS_BATCHES);
    std::fs::create_dir(fixture.path().join(NESTED)).unwrap();
    let stem = LONG_STEM_FILLER.repeat(cli::LONG_STEM_LENGTH);
    // boring:reason[24] Reuse the long names as fixture paths and borrowed arguments to a single CLI invocation.
    let other: Vec<_> = cli::BATCH_INDICES
        .map(|index| format!("{index:02}-{stem}.py"))
        .collect();
    // Force the alias selectors into separate argument batches.
    for file in &other {
        // Keep the padding files free of additional diagnostics.
        fixture.create(file, EMPTY_PYTHON);
    }
    let baseline = run_ruff(&fixture);
    assert_eq!(baseline.status.code(), Some(1), "{:?}", baseline.stderr);
    let ruff = std::env::var(cli::TEST_RUFF_ENV).unwrap_or_else(|_| cli::RUFF.into());
    let absolute = fixture.path().join(BUILD_PY);
    let options = [cli::RUFF_FLAG, &ruff, cli::FORMAT_FLAG, cli::JSON, BUILD_PY];
    let aliases = [
        DOT_RELATIVE_BUILD_PY,
        NESTED_BUILD_PY,
        absolute.to_str().unwrap(),
    ];
    // boring:reason[24] The CLI accepts a single argument slice containing both aliases and the intervening batch.
    let args: Vec<_> = options
        .into_iter()
        .chain(other.iter().map(String::as_str))
        .chain(aliases)
        .collect();
    let batched = fixture.run(cli::CHECK_PYTHON_SCRIPTS, &args);
    assert_eq!(batched.status.code(), Some(1), "{:?}", batched.stderr);
    assert_eq!(batched.stdout, baseline.stdout);
}

const PRUNED_CASE: &str = "prune-explicit-inputs";
const EXCLUDED: &str = "fixtures/example.py";
const ALIAS: &str = "fixtures-old/../fixtures/example.py";
const RETAINED: &str = "fixtures-old/example.py";
const ABSENT_RUFF: &str = "./no-such-ruff";

#[test]
fn a_fully_excluded_script_list_does_not_invoke_ruff() {
    let project = Fixture::from_project(PRUNED_CASE);
    let output = project.run(
        cli::CHECK_PYTHON_SCRIPTS,
        &[
            cli::FORMAT_FLAG,
            cli::JSON,
            cli::RUFF_FLAG,
            ABSENT_RUFF,
            EXCLUDED,
            ALIAS,
        ],
    );
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn retained_scripts_keep_their_findings_after_pruning() {
    let project = Fixture::from_project(PRUNED_CASE);
    let ruff = std::env::var(cli::TEST_RUFF_ENV).unwrap_or_else(|_| cli::RUFF.into());
    let output = project.run(
        cli::CHECK_PYTHON_SCRIPTS,
        &[
            cli::FORMAT_FLAG,
            cli::JSON,
            cli::RUFF_FLAG,
            &ruff,
            EXCLUDED,
            ALIAS,
            RETAINED,
        ],
    );
    assert_eq!(output.status.code(), Some(cli::FINDINGS), "{output:?}");
    let rows: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row["path"] == RETAINED));
}

const SUBPROCESS_POLICY: &str = "subprocess-policy";
#[test]
#[ignore = "requires Ruff in the selected tool environment"]
fn only_explicit_propagation_or_an_immediate_result_check_is_accepted() {
    let fixture = Fixture::from_project(SUBPROCESS_POLICY);
    let output = run_ruff(&fixture);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const LINES: &[u64] = &[7, 10, 11, 12, 13, 16, 18, 19, 20];
    assert_eq!(findings.len(), LINES.len(), "{findings:?}");
    // Each call retains its original script location after semantic resolution.
    // boring:reason[26] zip pairs each ordered diagnostic with the line it must identify.
    for (row, line) in findings.iter().zip(LINES) {
        // The same policy covers both direct and aliased invocations.
        assert_eq!(row["rule"], "PYTHON_SCRIPT_SUBPROCESS_CHECK");
        assert_eq!(row["line"], *line);
        assert_eq!(row["path"], BUILD_PY);
    }
}
