mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn reviews_string_match_inside_nested_python_suites() {
    let fixture = Fixture::from_project("review-python-string-match-inside-exception-handler");
    fixture.use_crlf("state.py");
    let result = fixture.run("check-python-strings", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "PYTHON_STRING_MATCH");
    assert_eq!(findings[0]["severity"], "review");
    assert_eq!(findings[0]["line"], 5);
    let relaxed = fixture.run(
        "check-python-strings",
        &["--min-values", "4", "--format", "json"],
    );
    assert_eq!(relaxed.status.code(), Some(0), "{:?}", relaxed);
}

#[test]
fn ignores_guards_and_mapping_keys_and_deduplicates_literal_values() {
    let fixture = Fixture::from_project("ignore-python-guarded-and-nonvalue-string-patterns");
    let result = fixture.run("check-python-strings", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}
