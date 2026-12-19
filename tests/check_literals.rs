mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn rust_checks_calls_conditions_patterns_and_numbers_outside_named_definitions() {
    let fixture = Fixture::from_project("rust-literals-across-source-constructs");
    let output = fixture.run("check-literals", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|item| {
            assert_eq!(item["rule_number"], 22);
            assert_eq!(item["severity"], "review");
            item["line"].as_u64().unwrap()
        })
        .collect();
    assert_eq!(lines, [9, 10, 11, 11, 12, 13, 13, 13]);
}

#[test]
fn python_checks_nested_expressions_without_counting_named_values_or_docstrings() {
    let fixture = Fixture::from_project("python-literals-across-source-constructs");
    let output = fixture.run("check-literals", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|item| {
            assert_eq!(item["rule_number"], 23);
            assert_eq!(item["severity"], "review");
            item["line"].as_u64().unwrap()
        })
        .collect();
    assert_eq!(lines, [8, 10, 11, 12, 15, 15, 16, 16, 17, 17]);
}

#[test]
fn selected_files_and_numeric_rule_exemptions_keep_languages_independent() {
    let fixture = Fixture::from_project("literal-rules-select-files-and-match-language-exemptions");
    fixture.write("unselected.rs", "not valid Rust");
    let exemption = fixture.run(
        "exempt",
        &[
            "22",
            "--file",
            "keep.rs",
            "--reason",
            "Protocol-defined value",
        ],
    );
    assert!(exemption.status.success(), "{exemption:?}");
    let output = fixture.run(
        "check-literals",
        &["keep.rs", "keep.py", "--format", "json"],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0]["rule_number"], 23);
    assert_eq!(findings[0]["severity"], "review");
    assert_eq!(findings[1]["rule_number"], 22);
    assert_eq!(findings[1]["severity"], "exempt");
    let rescanned = fixture.run("check-literals", &["--format", "json"]);
    assert_eq!(rescanned.status.code(), Some(2), "{rescanned:?}");
    assert!(rescanned.stdout.is_empty());
}

#[test]
fn python_recognizes_enum_and_final_imports_without_trusting_shadowed_names() {
    let fixture =
        Fixture::from_project("python-enum-aliases-final-declarations-and-shadowed-imports");
    let result = fixture.run("check-literals", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    let lines: Vec<_> = findings
        .iter()
        .map(|item| item["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, [12, 15, 17]);
}

#[test]
fn python_resolves_comprehension_and_method_names_in_the_correct_scope() {
    let fixture = Fixture::from_project("python-comprehension-and-method-binding-boundaries");
    let result = fixture.run("check-literals", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["line"], 10);
}
