//! Rust streaming and memory reuse convention.

pub(super) const RULE: super::Rule = rule! {
    number: 52,
    code: "RUST_STREAMING_POLICY_REVIEW",
    title: "Rust streaming and memory reuse convention",
    requirements: "Document in the applicable AGENTS.md that lazy iteration is the default, memory reuse and valid lifetimes take precedence over functional style, and each materialization requires an explicit explanation of necessity and memory growth. Aim for O(1) extra space where possible. Review materialization and copying beyond the syntactic checks. Record the project decision with exempt 52 --repository --reason.",
    policy: RepositoryOnly,
    sources: [
        "src/funcs_for_check_cli.rs",
        "src/rust.rs",
        "src/rust/funcs_for_cargo_project.rs",
    ],
    source_check: None,
};
