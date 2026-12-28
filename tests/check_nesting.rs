pub mod cli;

use cli::Fixture;
use serde_json::Value;

const BRANCH_PY: &str = "branch.py";
const CASE_REJECT_PARTIAL_NESTING_RESULTS_AFTER_PARSE_ERROR: &str =
    "reject-partial-nesting-results-after-parse-error";
const CASE_REVIEW_PYTHON_NESTING_IN_ELSE_BODY: &str = "review-python-nesting-in-else-body";
const CASE_REVIEW_RUST_NESTING_WITH_INDEPENDENT_FUNCTION: &str =
    "review-rust-nesting-with-independent-function";
const INVALID_PYTHON: &str = "def run(";
const LIMIT_FOUR: &str = "4";
const Z_PY: &str = "z.py";

#[test]
fn rust_else_if_and_nested_function_keep_separate_depths() {
    let fixture = Fixture::from_project(CASE_REVIEW_RUST_NESTING_WITH_INDEPENDENT_FUNCTION);
    let output = fixture.run(cli::CHECK_NESTING, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["line"], 5);
    assert_eq!(findings[0]["rule"], "NESTING_DEPTH");
    assert_eq!(findings[0]["severity"], "review");
    let relaxed = fixture.run(
        cli::CHECK_NESTING,
        &[cli::MAX_DEPTH_FLAG, LIMIT_FOUR, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(relaxed.status.code(), Some(0));
    assert_eq!(relaxed.stdout, b"[]\n");
}

#[test]
fn python_elif_shares_a_level_and_else_containing_if_adds_a_level() {
    let fixture = Fixture::from_project(CASE_REVIEW_PYTHON_NESTING_IN_ELSE_BODY);
    fixture.use_crlf(BRANCH_PY);
    let output = fixture.run(cli::CHECK_NESTING, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["line"], 9);
    assert_eq!(findings[0]["path"], "branch.py");
}

#[test]
fn nesting_parse_failure_keeps_json_stdout_empty() {
    let fixture = Fixture::from_project(CASE_REJECT_PARTIAL_NESTING_RESULTS_AFTER_PARSE_ERROR);
    fixture.create(Z_PY, INVALID_PYTHON);
    let output = fixture.run(cli::CHECK_NESTING, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("z.py"));
}

#[test]
fn labelled_loop_reports_keyword_not_label() {
    const CASE: &str = "anchor-labelled-loop-on-keyword";
    let fixture = Fixture::from_project(CASE);
    const RULE: &str = "6";
    let rows = fixture.check_json(&[cli::RULE_FLAG, RULE], cli::FINDINGS);
    assert_eq!(Fixture::sites(&rows), [cli::site(6, 5)]);
}
