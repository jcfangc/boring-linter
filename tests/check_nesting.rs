mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn rust_else_if_and_nested_function_keep_separate_depths() {
    let fixture = Fixture::from_project("review-rust-nesting-with-independent-function");
    let output = fixture.run("check-nesting", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["line"], 5);
    assert_eq!(findings[0]["rule"], "NESTING_DEPTH");
    assert_eq!(findings[0]["severity"], "review");
    let relaxed = fixture.run("check-nesting", &["--max-depth", "4", "--format", "json"]);
    assert_eq!(relaxed.status.code(), Some(0));
    assert_eq!(relaxed.stdout, b"[]\n");
}

#[test]
fn python_elif_shares_a_level_and_else_containing_if_adds_a_level() {
    let fixture = Fixture::from_project("review-python-nesting-in-else-body");
    fixture.use_crlf("branch.py");
    let output = fixture.run("check-nesting", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["line"], 9);
    assert_eq!(findings[0]["path"], "branch.py");
}

#[test]
fn nesting_parse_failure_keeps_json_stdout_empty() {
    let fixture = Fixture::from_project("reject-partial-nesting-results-after-parse-error");
    fixture.write("z.py", "def run(");
    let output = fixture.run("check-nesting", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("z.py"));
}
