pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_ACCEPT_VARIABLE_LENGTH_AND_NAMED_PYTHON_RESULTS: &str =
    "accept-variable-length-and-named-python-results";
const CASE_REVIEW_PYTHON_CLASS_METHOD_RESULT_SIGNATURES: &str =
    "review-python-class-method-result-signatures";
const CASE_REVIEW_PYTHON_FIXED_TUPLE_RETURN_ANNOTATIONS: &str =
    "review-python-fixed-tuple-return-annotations";
const RESULTS_PY: &str = "results.py";

#[test]
fn reviews_sync_and_async_fixed_tuple_annotations() {
    let fixture = Fixture::from_project(CASE_REVIEW_PYTHON_FIXED_TUPLE_RETURN_ANNOTATIONS);
    fixture.use_crlf(RESULTS_PY);
    let output = fixture.run(cli::CHECK_PYTHON_RESULTS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0]["line"], 2);
    assert_eq!(findings[1]["line"], 4);
    assert!(
        findings
            .iter()
            .all(|item| item["rule"] == "PYTHON_RESULT_TUPLE" && item["severity"] == "review")
    );
}

#[test]
fn accepts_variadic_tuples_and_named_types() {
    let fixture = Fixture::from_project(CASE_ACCEPT_VARIABLE_LENGTH_AND_NAMED_PYTHON_RESULTS);
    let output = fixture.run(cli::CHECK_PYTHON_RESULTS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
fn reviews_class_methods_without_treating_nested_functions_as_api() {
    let fixture = Fixture::from_project(CASE_REVIEW_PYTHON_CLASS_METHOD_RESULT_SIGNATURES);
    let output = fixture.run(cli::CHECK_PYTHON_RESULTS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const EXPECTED_LINES: &[u64] = &[4, 6, 9];
    cli::assert_lines(&findings, EXPECTED_LINES);
    assert!(
        findings[2]["cause"]
            .as_str()
            .unwrap()
            .contains("Report.Nested.read")
    );
}
