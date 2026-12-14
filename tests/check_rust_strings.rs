mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn reviews_distinct_literals_in_alternatives_and_parentheses() {
    let fixture = Fixture::new("review-finite-rust-string-match-alternatives");
    fixture.write(
        "status.rs",
        r##"fn code(status: &str) -> u8 {
    match status {
        "ready" | r#"queued"# => 0,
        ("done") => 1,
        _ => 2,
    }
}
"##,
    );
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
    let fixture = Fixture::new("ignore-guarded-and-repeated-rust-string-patterns");
    fixture.write(
        "status.rs",
        r#"fn code(status: &str, ready: bool) -> u8 {
    match status {
        "guarded" if ready => 0,
        "same" | "\x73ame" => 1,
        "other" => 2,
        _ => 3,
    }
}
"#,
    );
    let output = fixture.run("check-rust-strings", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}
