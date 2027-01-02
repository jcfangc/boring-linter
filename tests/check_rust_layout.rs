pub mod cli;

use cli::Fixture;
use serde_json::Value;

const CASE_REJECT_PARTIAL_LAYOUT_REPORT_AFTER_PARSE_ERROR: &str =
    "reject-partial-layout-report-after-parse-error";
const CASE_REPORT_INLINE_IMPLEMENTATION_MODULE: &str = "report-inline-implementation-module";
const CASE_REPORT_INLINE_NAMED_TEST_MODULE: &str = "report-inline-named-test-module";
const CASE_REQUIRE_SEPARATE_FILE_FOR_INLINE_NATIVE_UNIT_TESTS: &str =
    "require-separate-file-for-inline-native-unit-tests";
const CASE_REVIEW_OWNER_NAME_AGAINST_TOP_LEVEL_RUST_TYPES: &str =
    "review-owner-name-against-top-level-rust-types";
const NOT_PARSED_OUTSIDE_THE_NAMING_CONVENTION: &str = "not parsed outside the naming convention";
const OTHER_RS: &str = "other.rs";
const STRUCT_Z: &str = "struct Z {";
const TYPE_CART_RS: &str = "type_cart.rs";
const TYPE_OWNER_RS: &str = "type_owner.rs";
const TYPE_Z_RS: &str = "type_z.rs";

#[test]
fn type_owner_filenames_match_top_level_definitions_only() {
    let fixture = Fixture::from_project(CASE_REVIEW_OWNER_NAME_AGAINST_TOP_LEVEL_RUST_TYPES);
    fixture.create(OTHER_RS, NOT_PARSED_OUTSIDE_THE_NAMING_CONVENTION);
    let output = fixture.run(cli::CHECK_RUST_LAYOUT, cli::JSON_OUTPUT);
    assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    const MISPLACED_TYPES: &[&str] = &["type_reexport.rs", "type_snake_case.rs", "type_wrong.rs"];
    assert!(
        findings
            .iter()
            .all(|item| item["rule"] == "RUST_TYPE_OWNER")
    );
    assert!(
        findings
            .iter()
            .map(|item| item[cli::PATH_KEY].as_str().unwrap())
            .eq(MISPLACED_TYPES.iter().copied()),
        "{findings:?}"
    );
}

#[test]
fn incomplete_type_owner_source_fails_without_partial_json() {
    let fixture = Fixture::from_project(CASE_REJECT_PARTIAL_LAYOUT_REPORT_AFTER_PARSE_ERROR);
    fixture.create(TYPE_Z_RS, STRUCT_Z);
    let result = fixture.run(cli::CHECK_RUST_LAYOUT, cli::JSON_OUTPUT);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("type_z.rs"));
}

#[test]
fn reports_inline_named_test_module() {
    let fixture = Fixture::from_project(CASE_REPORT_INLINE_NAMED_TEST_MODULE);

    // Parse failures must discard earlier layout findings.
    let output = fixture.run(
        cli::CHECK_RUST_LAYOUT,
        &[TYPE_OWNER_RS, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert!(
        findings
            .iter()
            .all(|item| item["rule"] == "RUST_TEST_MODULE")
    );
    assert_eq!(findings[0]["line"], 7);
}

#[test]
fn reports_inline_implementation_module() {
    let fixture = Fixture::from_project(CASE_REPORT_INLINE_IMPLEMENTATION_MODULE);

    // Check inline module placement through the dedicated layout command.
    let output = fixture.run(
        cli::CHECK_RUST_LAYOUT,
        &[TYPE_CART_RS, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert!(
        findings
            .iter()
            .all(|item| item["rule"] == "RUST_IMPL_MODULE")
    );
    assert_eq!(findings[0]["line"], 4);
}

#[test]
fn inline_native_unit_tests_require_an_owner_relative_file() {
    let fixture = Fixture::from_project(CASE_REQUIRE_SEPARATE_FILE_FOR_INLINE_NATIVE_UNIT_TESTS);
    let result = fixture.run(
        cli::CHECK_RUST_LAYOUT,
        &[TYPE_CART_RS, cli::FORMAT_FLAG, cli::JSON],
    );
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_TEST_MODULE");
    assert_eq!(findings[0]["line"], 2);
}

const ORDINARY: &str = "detect-inline-tests-outside-type-files";
const RUFF_SOURCE: &str = "src/funcs_for_ruff.rs";
const UNIT_MODULE: &str = "RUST_TEST_MODULE";
const TEST_ID: &str = "13";
const TEST_NUMBER: u64 = 13;
const OWNER_IDS: &str = "12,14";
const INLINES: usize = 3;
const LINES: [u64; INLINES] = [2, 7, 17];
const EXTERNAL: &str = "#[cfg(test)] mod tests_for_run_ruff_input;";
const CLEAN: i32 = 0;

#[test]
fn ordinary_rust_modules_must_store_unit_tests_in_child_files() {
    let project = Fixture::from_project(ORDINARY);
    let args = &[cli::RULE_FLAG, TEST_ID, RUFF_SOURCE];
    let rows = project.check_json(args, cli::FINDINGS);
    assert_eq!(rows.len(), INLINES);
    // Only real inline test modules contribute findings, in declaration order.
    assert!(
        rows.iter()
            .map(|row| row[cli::LINE_KEY].as_u64().unwrap())
            .eq(LINES)
    );
    // Check the source and diagnostic independently of the declaration order.
    for row in &rows {
        // The diagnostic belongs to the module name, including nested test modules.
        assert_eq!(row[cli::RULE_KEY], UNIT_MODULE);
        assert_eq!(row[cli::PATH_KEY], RUFF_SOURCE);
    }
    let layout = project.run(cli::CHECK_RUST_LAYOUT, cli::JSON_OUTPUT);
    assert_eq!(layout.status.code(), Some(cli::FINDINGS));
    assert_eq!(
        serde_json::from_slice::<Vec<Value>>(&layout.stdout).unwrap(),
        rows
    );
    assert!(
        project
            .check_json(&[cli::RULE_FLAG, OWNER_IDS, RUFF_SOURCE], CLEAN)
            .is_empty()
    );
    project.assert_default_findings(&[RUFF_SOURCE], TEST_NUMBER, &rows);
    project.stage(&[RUFF_SOURCE]);
    project.revise(RUFF_SOURCE, EXTERNAL);
    assert_eq!(
        project.check_json(&[cli::RULE_FLAG, TEST_ID, cli::STAGED_FLAG], cli::FINDINGS),
        rows
    );
    assert!(project.check_json(args, CLEAN).is_empty());
}
