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

#[test]
fn owned_rust_parameters_use_their_own_inline_reason() {
    let fixture = Fixture::new("borrow-parameters-by-default");
    fixture.write(
        "sample.rs",
        r#"fn consume(
    // boring:reason[50] The queue retains this string.
    accepted: String,
    missing: Vec<u8>,
    borrowed: &str,
    copy: usize,
) {}
struct Payload;
impl Payload {
    fn finish(self) {}
    fn inspect(&self) {}
}
"#,
    );
    let output = fixture.run("check", &["--rule", "50", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [4, 10]);
}

#[test]
fn unresolved_copy_types_are_review_candidates() {
    let fixture = Fixture::new("borrow-review-without-type-inference");
    fixture.write(
        "sample.rs",
        r#"#[derive(Clone, Copy)]
struct Wrapper<T>(T);
fn inspect<T: Copy>(value: T, wrapped: Wrapper<T>) {}
fn transfer(owned: String, borrowed: &str) {}
"#,
    );
    let output = fixture.run("check", &["--rule", "50", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [3, 3, 4]);
    assert!(findings.iter().all(|row| {
        row["remedy"]
            .as_str()
            .unwrap()
            .contains("unless the parameter type implements Copy")
    }));
}

#[test]
fn mutable_scope_reasons_belong_to_the_nearest_closing_brace() {
    let fixture = Fixture::new("mutable-scope-closing-reasons");
    fixture.write(
        "scopes.rs",
        r#"fn process() {
    let mut outer = 0;
    let result = {
        let (mut first, mut second) = (1, 2);
        first += second;
        second += 1;
        first + second
        // boring:reason[51] The two updates require the same bindings until their sum is computed.
    };
    {
        let mut value = result;
        value += 1;
    } // boring:reason[51] The value must stay mutable through the in-place update.
    {
        let mut missing = 0;
        missing += 1;
        let message = "// boring:reason[51] Fake reason.";
    }
    {
        let mut blank = 0;
        // boring:reason[51]
    }
    {
        let mut wrong = 0;
        // boring:reason[50] This is for a different rule.
    }
    let _ = &mut outer;
}
fn nested() { let mut a = 0; { let mut b = 1; } } // boring:reason[51] Outer scope only.
fn borrow(value: &mut u32) { *value += 1; }
"#,
    );
    let output = fixture.run("check", &["--rule", "51", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [18, 22, 26, 28, 29]);
    assert!(findings.iter().all(|row| row["rule_number"] == 51));
}

#[test]
fn materialization_review_uses_standard_library_spellings() {
    let fixture = Fixture::new("standard-materialization-boundary");
    fixture.write(
        "sample.rs",
        r#"fn prepare(items: impl Iterator<Item = u32>) {
    let plain = Vec::new();
    let set = std::collections::HashSet::with_capacity(10);
    let third_party = ahash::AHashSet::new();
    let explicit_custom = custom::Vec::new();
    let external = AHashMap::new();
    let custom_macro = custom::vec![1, 2];
    let standard_macro = std::vec![1, 2];
    let materialized = Iterator::collect::<Vec<_>>(items);
    let custom_collect = project::Iterator::collect(items);
}
"#,
    );
    let output = fixture.run("check", &["--rule", "24", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|row| row["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [2, 3, 8, 9]);
}
