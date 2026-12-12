mod lab_for_cli;

use lab_for_cli::Fixture;
use serde_json::Value;

#[test]
fn reports_tuple_payloads_without_reporting_the_error_channel() {
    let fixture = Fixture::new("review-positional-rust-success-payloads");
    fixture.write(
        "report.rs",
        concat!(
            "fn direct() -> (u8, bool) { (1, true) }\n",
            "fn fallible() -> Result<(u8, bool), ()> { Ok(direct()) }\n",
            "fn scalar() -> Result<u8, (u8, bool)> { Ok(1) }\n",
            "struct Named { count: u8, ready: bool }\n",
            "fn named() -> std::result::Result<Named, ()> { todo!() }\n",
            "struct Source;\n",
            "impl Source { fn payload() -> core::result::Result<(u8, bool), ()> { todo!() } }\n",
        ),
    );
    let output = fixture.run("check-rust-results", &["--format", "json"]);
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
    let fixture = Fixture::new("accept-rust-trait-contract-and-noncomposite-results");
    fixture.write(
        "report.rs",
        concat!(
            "trait Protocol { fn step() -> (u8, bool); }\n",
            "struct Adapter;\n",
            "impl Protocol for Adapter { fn step() -> (u8, bool) { (0, true) } }\n",
            "fn unit() -> () {}\n",
            "fn one() -> (u8,) { (1,) }\n",
        ),
    );
    let output = fixture.run("check-rust-results", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(0), "{:?}", output);
    assert_eq!(output.stdout, b"[]\n");
}
