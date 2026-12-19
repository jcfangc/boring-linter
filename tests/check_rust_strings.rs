mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn reviews_distinct_literals_in_alternatives_and_parentheses() {
    let fixture = Fixture::from_project("review-finite-rust-string-match-alternatives");
    let output = fixture.run("check-rust-strings", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_STRING_MATCH");
    assert_eq!(findings[0]["severity"], "review");
    assert_eq!(findings[0]["line"], 2);
    let relaxed = fixture.run(
        "check-rust-strings",
        &["--min-values", "4", "--format", "json"],
    );
    assert_eq!(relaxed.status.code(), Some(0), "{:?}", relaxed);
    assert_eq!(relaxed.stdout, b"[]\n");
}

#[test]
fn skips_guarded_patterns_and_deduplicates_decoded_literals() {
    let fixture = Fixture::from_project("ignore-guarded-and-repeated-rust-string-patterns");
    let output = fixture.run("check-rust-strings", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}
