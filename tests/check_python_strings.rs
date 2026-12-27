pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_IGNORE_PYTHON_GUARDED_AND_NONVALUE_STRING_PATTERNS: &str =
    "ignore-python-guarded-and-nonvalue-string-patterns";
const CASE_REVIEW_PYTHON_STRING_MATCH_INSIDE_EXCEPTION_HANDLER: &str =
    "review-python-string-match-inside-exception-handler";
const LIMIT_FOUR: &str = "4";
const STATE_PY: &str = "state.py";

#[test]
fn reviews_string_match_inside_nested_python_suites() {
    let fixture = Fixture::from_project(CASE_REVIEW_PYTHON_STRING_MATCH_INSIDE_EXCEPTION_HANDLER);
    fixture.use_crlf(STATE_PY);
    let result = fixture.run(cli::CHECK_PYTHON_STRINGS, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(1), "{:?}", result);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "PYTHON_STRING_MATCH");
    assert_eq!(findings[0]["severity"], "review");
    assert_eq!(findings[0]["line"], 5);
    let relaxed = fixture.run(
        cli::CHECK_PYTHON_STRINGS,
        &[
            cli::MIN_VALUES_FLAG,
            LIMIT_FOUR,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert_eq!(relaxed.status.code(), Some(0), "{:?}", relaxed);
}

#[test]
fn ignores_guards_and_mapping_keys_and_deduplicates_literal_values() {
    let fixture = Fixture::from_project(CASE_IGNORE_PYTHON_GUARDED_AND_NONVALUE_STRING_PATTERNS);
    let result = fixture.run(cli::CHECK_PYTHON_STRINGS, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(0), "{:?}", result);
    assert_eq!(result.stdout, b"[]\n");
}
