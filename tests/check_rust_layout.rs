mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn type_owner_filenames_match_top_level_definitions_only() {
    let fixture = Fixture::new("review-owner-name-against-top-level-rust-types");
    fixture.write(
        "type_http_client.rs",
        "#[cfg(feature = \"http\")]\npub struct HTTPClient;\nstruct Helper;",
    );
    fixture.write(
        "type_wrong.rs",
        "struct Actual; mod inner { struct Wrong; }",
    );
    fixture.write("type_reexport.rs", "pub use dependency::Reexport;");
    fixture.write("type_generated.rs", "include!(\"generated.rs\");");
    fixture.write("type_snake_case.rs", "struct Snake_Case;");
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
    let fixture = Fixture::new("reject-partial-layout-report-after-parse-error");
    fixture.write("type_a.rs", "struct Other;");
    fixture.write("type_z.rs", "struct Z {");
    let result = fixture.run("check-rust-layout", &["--format", "json"]);
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("type_z.rs"));
}

#[test]
fn reports_inline_named_test_module() {
    let fixture = Fixture::new("report-inline-named-test-module");
    std::fs::create_dir(fixture.0.join("type_owner")).unwrap();
    fixture.write(
        "type_owner.rs",
        concat!(
            "struct Owner;\n",
            "#[cfg(test)]\nmod tests_for_save;\n",
            "#[cfg(test)]\nmod tests_for_restore;\n",
            "#[cfg(test)]\nmod tests_for_inline {}\n",
            "#[cfg(test)]\n#[path = \"external.rs\"]\nmod tests_for_external;\n",
            "#[cfg(all(test, feature = \"db\"))]\nmod tests_for_optional;\n",
        ),
    );
    fixture.write("type_owner/tests_for_save.rs", "#[test] fn saves() {}");
    fixture.write("tests_for_restore.rs", "#[test] fn restores() {}");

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
    let fixture = Fixture::new("report-inline-implementation-module");
    std::fs::create_dir(fixture.0.join("type_cart")).unwrap();
    fixture.write(
        "type_cart.rs",
        concat!(
            "struct Cart;\n",
            "mod impls_for_items;\n",
            "mod impls_for_totals;\n",
            "mod impls_for_checkout {}\n",
            "#[path = \"elsewhere.rs\"]\nmod impls_for_import;\n",
            "#[cfg(feature = \"serde\")]\nmod impls_for_serialization;\n",
            "mod conventional_helper;\n",
        ),
    );
    fixture.write("type_cart/impls_for_items.rs", "impl super::Cart {}");
    fixture.write("impls_for_totals.rs", "impl super::Cart {}");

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
    let fixture = Fixture::new("require-separate-file-for-inline-native-unit-tests");
    fixture.write(
        "type_cart.rs",
        concat!(
            "struct Cart;\n",
            "#[cfg(test)] mod tests { #[test] fn saves() {} }\n",
            "#[cfg(test)] mod fixtures { fn cart() {} }\n",
            "#[cfg(test)] mod custom { #[other::test] fn runs() {} }\n",
            "#[cfg(all(test, feature = \"db\"))] mod optional { #[test] fn saves() {} }\n",
        ),
    );
    let result = fixture.run("check-rust-layout", &["type_cart.rs", "--format", "json"]);
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    let findings: Vec<Value> = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0]["rule"], "RUST_TEST_MODULE");
    assert_eq!(findings[0]["line"], 2);
}
