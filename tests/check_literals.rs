pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_LITERAL_RULES_SELECT_FILES_AND_MATCH_LANGUAGE_EXEMPTIONS: &str =
    "literal-rules-select-files-and-match-language-exemptions";
const CASE_PYTHON_COMPREHENSION_AND_METHOD_BINDING_BOUNDARIES: &str =
    "python-comprehension-and-method-binding-boundaries";
const CASE_PYTHON_ENUM_ALIASES_FINAL_DECLARATIONS_AND_SHADOWED_IMPORTS: &str =
    "python-enum-aliases-final-declarations-and-shadowed-imports";
const CASE_PYTHON_LITERALS_ACROSS_SOURCE_CONSTRUCTS: &str =
    "python-literals-across-source-constructs";
const CASE_RUST_LITERALS_ACROSS_SOURCE_CONSTRUCTS: &str = "rust-literals-across-source-constructs";
const KEEP_PY: &str = "keep.py";
const KEEP_RS: &str = "keep.rs";
const NOT_VALID_RUST: &str = "not valid Rust";
const PROTOCOL_DEFINED_VALUE: &str = "Protocol-defined value";
const RULE_22: &str = "22";
const UNSELECTED_RS: &str = "unselected.rs";

#[test]
fn rust_checks_calls_conditions_patterns_and_numbers_outside_named_definitions() {
    let fixture = Fixture::from_project(CASE_RUST_LITERALS_ACROSS_SOURCE_CONSTRUCTS);
    let output = fixture.run(cli::CHECK_LITERALS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        findings
            .iter()
            .all(|item| item["rule_number"] == 22 && item["severity"] == "review"),
        "{findings:?}"
    );
    const EXPECTED_LINES: &[u64] = &[9, 10, 11, 11, 12, 13, 13, 13];
    cli::assert_lines(&findings, EXPECTED_LINES);
}

#[test]
fn python_checks_nested_expressions_without_counting_named_values_or_docstrings() {
    let fixture = Fixture::from_project(CASE_PYTHON_LITERALS_ACROSS_SOURCE_CONSTRUCTS);
    let output = fixture.run(cli::CHECK_LITERALS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        findings
            .iter()
            .all(|item| item["rule_number"] == 23 && item["severity"] == "review"),
        "{findings:?}"
    );
    const EXPECTED_LINES: &[u64] = &[8, 10, 11, 12, 15, 15, 16, 16, 17, 17];
    cli::assert_lines(&findings, EXPECTED_LINES);
}

#[test]
fn selected_files_and_numeric_rule_exemptions_keep_languages_independent() {
    let fixture =
        Fixture::from_project(CASE_LITERAL_RULES_SELECT_FILES_AND_MATCH_LANGUAGE_EXEMPTIONS);
    fixture.create(UNSELECTED_RS, NOT_VALID_RUST);
    let exemption = fixture.run(
        cli::EXEMPT,
        &[
            RULE_22,
            cli::FILE_FLAG,
            KEEP_RS,
            cli::REASON_FLAG,
            PROTOCOL_DEFINED_VALUE,
        ],
    );
    assert!(exemption.status.success(), "{exemption:?}");
    let output = fixture.run(
        cli::CHECK_LITERALS,
        &[KEEP_RS, KEEP_PY, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 2);
    assert_eq!(findings[0]["rule_number"], 23);
    assert_eq!(findings[0]["severity"], "review");
    assert_eq!(findings[1]["rule_number"], 22);
    assert_eq!(findings[1]["severity"], "exempt");
    let rescanned = fixture.run(cli::CHECK_LITERALS, cli::JSON_OUTPUT);
    assert_eq!(rescanned.status.code(), Some(2), "{rescanned:?}");
    assert!(rescanned.stdout.is_empty());
}

#[test]
fn python_recognizes_enum_and_final_imports_without_trusting_shadowed_names() {
    let fixture =
        Fixture::from_project(CASE_PYTHON_ENUM_ALIASES_FINAL_DECLARATIONS_AND_SHADOWED_IMPORTS);
    let result = fixture.run(cli::CHECK_LITERALS, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    const EXPECTED_LINES: &[u64] = &[12, 15, 17];
    cli::assert_lines(&findings, EXPECTED_LINES);
}

#[test]
fn python_resolves_comprehension_and_method_names_in_the_correct_scope() {
    let fixture = Fixture::from_project(CASE_PYTHON_COMPREHENSION_AND_METHOD_BINDING_BOUNDARIES);
    let result = fixture.run(cli::CHECK_LITERALS, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["line"], 10);
}

#[test]
fn enum_member_shadows_import_only_inside_the_class() {
    const CASE: &str = "python-enum-member-shadows-import";
    let fixture = Fixture::from_project(CASE);
    let output = fixture.run(cli::CHECK_LITERALS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const NESTED_ASSIGNMENT: &[u64] = &[6];
    cli::assert_lines(&findings, NESTED_ASSIGNMENT);
}

const ENUM_BRANCHES: &str = "enum-branches";
#[test]
fn enum_aliases_do_not_leak_to_siblings_or_unproven_joins() {
    let fixture = Fixture::from_project(ENUM_BRANCHES);
    let output = fixture.run(cli::CHECK_LITERALS, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(cli::FINDINGS));
    let diagnostics: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const WANTED: &[u64] = &[6, 13, 15, 25];
    cli::assert_lines(&diagnostics, WANTED);
}
