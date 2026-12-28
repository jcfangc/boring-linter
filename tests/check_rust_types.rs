pub mod cli;

use cli::Fixture;

const CASE_ANY_NATIVE_CLIPPY_POLICY: &str = "any-native-clippy-policy";
const CLIPPY_TOML: &str = "clippy.toml";

const DISALLOWED_TYPES_CORE_ANY_ANY: &str = "disallowed-types = [\"core::any::Any\"]";
const DISALLOWED_TYPES_STD_COLLECTIONS_HASHMAP: &str =
    "disallowed-types = [\"std::collections::HashMap\"]";
const RULE_10: &str = "10";

#[test]
fn detects_missing_or_ineffective_clippy_policy() {
    let fixture = Fixture::from_project(CASE_ANY_NATIVE_CLIPPY_POLICY);
    // A valid restriction on an unrelated type must not satisfy the Any probe.
    fixture.create(CLIPPY_TOML, DISALLOWED_TYPES_STD_COLLECTIONS_HASHMAP);
    let selection = &[cli::RULE_FLAG, RULE_10];
    let findings = fixture.check_json(selection, cli::FINDINGS);
    assert_eq!(findings[0]["rule"], "RUST_ANY_TYPE");
    assert!(
        findings[0]["cause"]
            .as_str()
            .unwrap()
            .contains("Missing diagnostics")
    );
    // Change only the disallowed type and require the native diagnostic to appear.
    fixture.revise(CLIPPY_TOML, DISALLOWED_TYPES_CORE_ANY_ANY);
    assert!(fixture.check_json(selection, cli::SUCCESS).is_empty());
}
