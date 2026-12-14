mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
fn detects_missing_or_ineffective_clippy_policy() {
    let fixture = Fixture::new("any-native-clippy-policy");
    fixture.write(
        "Cargo.toml",
        concat!(
            "[package]\nname = \"any-policy\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
            "[lints.clippy]\ndisallowed_types = \"warn\"\n",
        ),
    );
    fixture.write("boundary.rs", "pub fn boundary(_: u32) {}\n");
    for config in [
        "disallowed-types = [\"std::collections::HashMap\"]",
        "disallowed-types = [\"core::any::Any\"]",
    ] {
        fixture.write("clippy.toml", config);
        let output = fixture.run("check", &["--rule", "10", "--format", "json"]);
        let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
        if config.contains("core::any::Any") {
            assert_eq!(output.status.code(), Some(0), "{output:?}");
            assert!(findings.is_empty());
        } else {
            assert_eq!(output.status.code(), Some(1), "{output:?}");
            assert_eq!(findings[0]["rule"], "RUST_ANY_TYPE");
            assert!(
                findings[0]["cause"]
                    .as_str()
                    .unwrap()
                    .contains("Missing diagnostics")
            );
        }
    }
}
