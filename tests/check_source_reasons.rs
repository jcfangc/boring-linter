mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn inline_reason_and_lock_are_alternatives_with_inline_precedence() {
    let fixture = Fixture::new("inline-source-reasons-and-lock-exemptions");
    fixture.write(
        "loops.rs",
        r#"fn process(input: impl Iterator<Item = u32>) {
    // boring:reason[24] Ordering needs all rows; the input is capped at 500.
    let rows: Vec<_> = input.collect();
    for row in rows {
        if ready(row) {}
    }
    let other = Vec::new();
}
"#,
    );
    let first = fixture.run("check-loop-usage", &["--format", "json"]);
    assert_eq!(first.status.code(), Some(1), "{first:?}");
    let findings: Vec<Value> = serde_json::from_slice(&first.stdout).unwrap();
    let sites: Vec<_> = findings
        .iter()
        .map(|item| {
            (
                item["rule_number"].as_u64().unwrap(),
                item["line"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(sites, [(25, 5), (24, 7)]);
    for (rule, reason) in [("24", "Container cache"), ("25", "Per-item condition")] {
        let write = fixture.run("exempt", &[rule, "--file", "loops.rs", "--reason", reason]);
        assert!(write.status.success(), "{write:?}");
    }
    let second = fixture.run("check-loop-usage", &["--format", "json"]);
    assert_eq!(second.status.code(), Some(0), "{second:?}");
    let findings: Vec<Value> = serde_json::from_slice(&second.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert!(findings.iter().all(|item| item["severity"] == "exempt"));
}

#[test]
fn tuple_review_uses_ast_and_only_accepts_real_local_comments() {
    let fixture = Fixture::new("tuple-review-ignores-pretend-reasons");
    fixture.write("tuples.py", "ok = (1)\n# boring:reason[26] External callback contract.\nallowed = (1, 2)\n# boring:reason[24] Wrong rule.\nflagged = (1, 2)\nvalue: tuple[int]\n");
    fixture.write(
        "tuples.rs",
        r#"fn run() {
    let _ = ();
    /*
    // boring:reason[26] Pretend exemption.
    */
    let _ = (1, 2);
    // boring:reason[26] External callback contract.
    let _ = (3, 4);
}
"#,
    );
    let output = fixture.run("check-tuples", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 3);
    assert_eq!(findings[0]["line"], 5);
    assert_eq!(findings[1]["path"], "tuples.py");
    assert_eq!(findings[1]["line"], 6);
    assert_eq!(findings[2]["path"], "tuples.rs");
    assert_eq!(findings[2]["line"], 6);
    assert!(findings.iter().all(|item| item["rule_number"] == 26));
}
