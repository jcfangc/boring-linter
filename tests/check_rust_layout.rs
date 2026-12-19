mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn type_owner_filenames_match_top_level_definitions_only() {
    let fixture = Fixture::from_project("review-owner-name-against-top-level-rust-types");
    fixture.write("other.rs", "not parsed outside the naming convention");
    let output = fixture.run("check-rust-layout", &["--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{:?}", output.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let paths: Vec<_> = findings
        .iter()
        .map(|item| {
            assert_eq!(item["rule"], "RUST_TYPE_OWNER");
            item["path"].as_str().unwrap()
        })
        .collect();
    assert_eq!(
        paths,
        ["type_reexport.rs", "type_snake_case.rs", "type_wrong.rs"]
    );
}

#[test]
fn incomplete_type_owner_source_fails_without_partial_json() {
    let fixture = Fixture::from_project("reject-partial-layout-report-after-parse-error");
    fixture.write("type_z.rs", "struct Z {");
    let result = fixture.run("check-rust-layout", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("type_z.rs"));
}

#[test]
fn reports_inline_named_test_module() {
    let fixture = Fixture::from_project("report-inline-named-test-module");

    let output = fixture.run("check-rust-layout", &["type_owner.rs", "--format", "json"]);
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
    let fixture = Fixture::from_project("report-inline-implementation-module");

    let output = fixture.run("check-rust-layout", &["type_cart.rs", "--format", "json"]);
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
    let fixture = Fixture::from_project("require-separate-file-for-inline-native-unit-tests");
    let result = fixture.run("check-rust-layout", &["type_cart.rs", "--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_TEST_MODULE");
    assert_eq!(findings[0]["line"], 2);
}
