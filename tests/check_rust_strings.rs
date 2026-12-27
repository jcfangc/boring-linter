pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_IGNORE_GUARDED_AND_REPEATED_RUST_STRING_PATTERNS: &str =
    "ignore-guarded-and-repeated-rust-string-patterns";
const CASE_REVIEW_FINITE_RUST_STRING_MATCH_ALTERNATIVES: &str =
    "review-finite-rust-string-match-alternatives";
const LIMIT_FOUR: &str = "4";

#[test]
fn reviews_distinct_literals_in_alternatives_and_parentheses() {
    let fixture = Fixture::from_project(CASE_REVIEW_FINITE_RUST_STRING_MATCH_ALTERNATIVES);
    let output = fixture.run(cli::CHECK_RUST_STRINGS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_STRING_MATCH");
    assert_eq!(findings[0]["severity"], "review");
    assert_eq!(findings[0]["line"], 2);
    let relaxed = fixture.run(
        cli::CHECK_RUST_STRINGS,
        &[
            cli::MIN_VALUES_FLAG,
            LIMIT_FOUR,
            cli::FORMAT_FLAG,
            cli::JSON,
        ],
    );
    assert_eq!(relaxed.status.code(), Some(0), "{:?}", relaxed);
    assert_eq!(relaxed.stdout, b"[]\n");
}

#[test]
fn skips_guarded_patterns_and_deduplicates_decoded_literals() {
    let fixture = Fixture::from_project(CASE_IGNORE_GUARDED_AND_REPEATED_RUST_STRING_PATTERNS);
    let output = fixture.run(cli::CHECK_RUST_STRINGS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}
