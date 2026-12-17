mod test_support_for_cli;

use serde_json::Value;
use test_support_for_cli::Fixture;

#[test]
#[ignore = "requires the rust-analyzer toolchain component"]
fn resolves_module_owners_and_type_aliases() {
    let fixture = Fixture::new("rust analyzer ownership regression");
    fixture.write(
        "Cargo.toml",
        "[package]\nname = \"owner_fixture\"\nversion = \"0.0.0\"\nedition = \"2024\"\n[lib]\npath = \"lib.rs\"\n",
    );
    fixture.write(
        "lib.rs",
        r#"
pub mod orders {
    pub struct Account;
    pub mod parse {
        mod tests_for_parse;
        mod test_support_for_validate {}
        mod funcs_for_normalization { #![doc = "theme: parsing"] }
    }
    pub mod validate {}
    mod funcs_for_normalization;
    mod tests_for_unknown {}
    mod impls_for_account {
        use super::Account as Renamed;
        impl Renamed { pub fn value() {} }
    }
}
mod misplaced {
    use crate::orders::Account as Renamed;
    impl Renamed { pub fn misplaced() {} }
}
mod type_not_a_type {
    fn not_a_type() {}
}
mod second { mod parse {} }
mod third { mod parse { mod funcs_for_parse { #![doc = "Keep parsing helpers together."] } } }
mod tests_for_parse {}
mod test_support_for_parse__validate {}
mod tests {}
mod group {
    pub struct First;
    pub struct Second;
    mod impls_for_first {
        impl super::Second { pub fn different_owner() {} }
    }
}
mod funcs_for_empty { #![doc = "theme: empty\nTODO"] }
mod funcs_for_parse__validate {}
mod funcs_for_scope { #![doc = "theme: scope\nscope: crate\nExplanation."] }
mod themed {
    pub struct Account;
    mod impls_for_validation {
        //! theme: validation
        //! Check the account invariants before storing it.
        impl super::Account { pub fn validate() {} }
    }
    mod impls_for_storage {
        //! theme: storage
        //! TODO
        impl super::Account { pub fn store() {} }
    }
    mod impls_for_remote {
        //! theme: remote
        //! Implement remote checks alongside one another.
        impl crate::orders::Account { pub fn remote() {} }
    }
}
"#,
    );
    std::fs::create_dir_all(fixture.0.join("orders/parse")).unwrap();
    fixture.write("orders/parse/tests_for_parse.rs", "#[test] fn works() {}\n");

    fixture.write(
        "orders/funcs_for_normalization.rs",
        "//! theme: normalization\n//! Normalize the order input before parsing.\n",
    );

    // The fixture has no dependencies. Cargo can skip registry requests for sysroot tooling.
    let output = test_support_for_cli::cli()
        .current_dir(&fixture.0)
        .env("CARGO_NET_OFFLINE", "true")
        .args(["check", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let actual: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let actual: Vec<_> = actual
        .iter()
        .filter(|finding| finding["rule"] == "RUST_OWNER_MODULE")
        .map(|finding| {
            assert_eq!(finding["rule_number"], 27);
            (
                finding["path"].as_str().unwrap(),
                finding["line"].as_u64().unwrap(),
                finding["cause"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        actual,
        [
            (
                "lib.rs",
                6,
                "Declare test_support_for_validate under crate::orders::validate."
            ),
            (
                "lib.rs",
                7,
                "Declare exactly one module doc field `theme: normalization`."
            ),
            (
                "lib.rs",
                11,
                "The declared owner \"unknown\" is missing or ambiguous."
            ),
            (
                "lib.rs",
                19,
                "This impl belongs in crate::orders or one of its child modules."
            ),
            (
                "lib.rs",
                21,
                "Declare type \"not_a_type\" in its owner module."
            ),
            (
                "lib.rs",
                26,
                "The declared owner \"parse\" is missing or ambiguous."
            ),
            ("lib.rs", 27, "test_support_for_ declares one target."),
            ("lib.rs", 28, "Name a unit-test module tests_for_<target>."),
            (
                "lib.rs",
                33,
                "impls_for_first declares impls for \"first\", but this impl has Self type \"second\".",
            ),
            (
                "lib.rs",
                36,
                "Add inner module docs explaining why these functions belong together."
            ),
            (
                "lib.rs",
                37,
                "Use funcs_for_<snake_case_name> as the module name."
            ),
            (
                "lib.rs",
                38,
                "Module docs use the mod declaration for scope and the module name for a concrete target."
            ),
            (
                "lib.rs",
                46,
                "Add inner module docs explaining why these impls belong to this theme."
            ),
            (
                "lib.rs",
                54,
                "This impl belongs in crate::orders or one of its child modules."
            ),
        ],
    );
}

#[test]
fn test_placement_can_be_exempted_at_repository_scope() {
    let fixture = Fixture::new("rust test placement reminder");
    let check = || fixture.run("check", &["--rule", "44", "--format", "json"]);
    let first = check();
    assert_eq!(first.status.code(), Some(1));
    let reason = "AGENTS.md records the Rust test placement convention.";
    let exempt = fixture.run("exempt", &["44", "--repository", "--reason", reason]);
    assert!(exempt.status.success(), "{exempt:?}");
    let second = check();
    assert_eq!(second.status.code(), Some(0), "{second:?}");
    let findings: Vec<Value> = serde_json::from_slice(&second.stdout).unwrap();
    assert_eq!(findings[0]["rule_number"], 44);
    assert_eq!(findings[0]["exemption_reason"], reason);
}

#[test]
fn property_test_review_has_an_independent_repository_exemption() {
    let fixture = Fixture::new("rust property test reminder");
    let check = || fixture.run("check", &["--rule", "44,49", "--format", "json"]);
    assert_eq!(check().status.code(), Some(1));
    let reason = "AGENTS.md records when to use proptest.";
    let exempt = fixture.run("exempt", &["49", "--repository", "--reason", reason]);
    assert!(exempt.status.success(), "{exempt:?}");
    let output = check();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    let property = findings
        .iter()
        .find(|row| row["rule_number"] == 49)
        .unwrap();
    assert_eq!(property["exemption_reason"], reason);
    let placement = findings
        .iter()
        .find(|row| row["rule_number"] == 44)
        .unwrap();
    assert_eq!(placement["severity"], "review");
}

#[test]
fn streaming_policy_is_independent_of_materialization_review() {
    let fixture = Fixture::new("streaming-policy-and-materialization");
    fixture.write("sample.rs", "fn collect_all() { let _ = Vec::new(); }\n");
    let output = fixture.run(
        "exempt",
        &[
            "52",
            "--repository",
            "--reason",
            "AGENTS.md records the streaming and memory reuse convention.",
        ],
    );
    assert!(output.status.success(), "{output:?}");
    let output = fixture.run("check", &["--rule", "24,52", "--format", "json"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let findings: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        findings
            .iter()
            .find(|row| row["rule_number"] == 52)
            .unwrap()["severity"],
        "exempt"
    );
    assert_eq!(
        findings
            .iter()
            .find(|row| row["rule_number"] == 24)
            .unwrap()["severity"],
        "review"
    );
}
