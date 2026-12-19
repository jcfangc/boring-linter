//! Rust property test review.

pub(super) const RULE: super::Rule = rule! {
    number: 49,
    code: "RUST_PROPERTY_TEST_REVIEW",
    title: "Rust property test review",
    requirements: "Document in the applicable AGENTS.md when Rust property tests use proptest. Prioritize boundary values, unusual inputs, and generated samples. Record the project decision with exempt 49 --repository --reason.",
    policy: RepositoryOnly,
    sources: [
        "src/funcs_for_check_cli.rs",
        "src/rust.rs",
        "src/rust/funcs_for_cargo_project.rs",
    ],
    source_check: None,
};
