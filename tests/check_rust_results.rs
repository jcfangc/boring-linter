pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_ACCEPT_RUST_TRAIT_CONTRACT_AND_NONCOMPOSITE_RESULTS: &str =
    "accept-rust-trait-contract-and-noncomposite-results";
const CASE_REVIEW_LOCAL_SIGNATURES_INSIDE_TRAIT_IMPLEMENTATION: &str =
    "review-local-signatures-inside-trait-implementation";
const CASE_REVIEW_POSITIONAL_RUST_SUCCESS_PAYLOADS: &str =
    "review-positional-rust-success-payloads";
const CASE_REVIEW_RUST_TRAIT_DEFINED_RESULT_SIGNATURES: &str =
    "review-rust-trait-defined-result-signatures";

#[test]
fn reports_tuple_payloads_without_reporting_the_error_channel() {
    let fixture = Fixture::from_project(CASE_REVIEW_POSITIONAL_RUST_SUCCESS_PAYLOADS);
    let output = fixture.run(cli::CHECK_RUST_RESULTS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{:?}", output);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 3);
    assert_eq!(
        findings
            .iter()
            .map(|item| item["line"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [1, 2, 7]
    );
    assert!(
        findings
            .iter()
            .all(|item| item["rule"] == "RUST_RESULT_TUPLE" && item["severity"] == "review")
    );
}

#[test]
fn accepts_trait_contracts_and_tuples_without_multiple_positions() {
    let fixture = Fixture::from_project(CASE_ACCEPT_RUST_TRAIT_CONTRACT_AND_NONCOMPOSITE_RESULTS);
    let output = fixture.run(cli::CHECK_RUST_RESULTS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}

#[test]
fn reviews_local_trait_signatures_without_repeating_implementations() {
    let fixture = Fixture::from_project(CASE_REVIEW_RUST_TRAIT_DEFINED_RESULT_SIGNATURES);
    let output = fixture.run(cli::CHECK_RUST_RESULTS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const EXPECTED_LINES: &[u64] = &[2, 3];
    cli::assert_lines(&findings, EXPECTED_LINES);
}

#[test]
fn scans_locally_declared_functions_and_traits_inside_a_trait_implementation() {
    let fixture = Fixture::from_project(CASE_REVIEW_LOCAL_SIGNATURES_INSIDE_TRAIT_IMPLEMENTATION);
    let output = fixture.run(cli::CHECK_RUST_RESULTS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const EXPECTED_LINES: &[u64] = &[5, 6];
    cli::assert_lines(&findings, EXPECTED_LINES);
}
