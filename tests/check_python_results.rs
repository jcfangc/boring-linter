mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn reviews_sync_and_async_fixed_tuple_annotations() {
    let fixture = Fixture::from_project("review-python-fixed-tuple-return-annotations");
    fixture.use_crlf("results.py");
    let output = fixture.run("check-python-results", &["--format", "json"]);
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
    let fixture = Fixture::from_project("accept-variable-length-and-named-python-results");
    let output = fixture.run("check-python-results", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
fn reviews_class_methods_without_treating_nested_functions_as_api() {
    let fixture = Fixture::from_project("review-python-class-method-result-signatures");
    let output = fixture.run("check-python-results", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|item| item["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [4, 6, 9]);
    assert!(
        findings[2]["cause"]
            .as_str()
            .unwrap()
            .contains("Report.Nested.read")
    );
}
