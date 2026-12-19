//! Rust domain wrapper.

pub(super) const RULE: super::Rule = rule! {
    number: 15,
    code: "RUST_DOMAIN_WRAPPER",
    title: "Rust domain wrapper",
    requirements: "Review directly declared domain wrappers in a selected single-domain crate entry.",
    policy: SourceScoped,
    sources: [
        "src/funcs_for_single_domain_cli.rs",
        "src/rust.rs",
        "src/rust/funcs_for_cargo_metadata.rs",
        "src/rust/funcs_for_crate_layout.rs",
    ],
    source_check: None,
};
