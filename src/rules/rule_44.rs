//! Rust test placement convention.

pub(super) const RULE: super::Rule = rule! {
    number: 44,
    code: "RUST_TEST_PLACEMENT_REVIEW",
    title: "Rust test placement convention",
    requirements: "Document in the applicable AGENTS.md that public API acceptance and end-to-end tests go in the crate-root tests/ directory and implementation-specific unit tests go in nearby tests_for_ modules. Record the decision with exempt 44 --repository --reason.",
    policy: RepositoryOnly,
    sources: [
        "src/funcs_for_check_cli.rs",
        "src/rust.rs",
        "src/rust/funcs_for_cargo_project.rs",
    ],
    source_check: None,
};
