//! Rust Any type.

pub(super) const RULE: super::Rule = rule! {
    number: 10,
    code: "RUST_ANY_TYPE",
    title: "Rust Any type",
    requirements: "Verify Clippy reports the standard Any trait in the project policy probe.",
    policy: SourceScoped,
    sources: [
        "scripts/check_native_policy.py",
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_native_type_policy.rs",
    ],
    source_check: None,
};
