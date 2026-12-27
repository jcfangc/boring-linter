//! Rust magic literal candidate.

pub(super) const RULE: super::Rule = rule! {
    number: 22,
    code: "RUST_MAGIC_LITERAL",
    title: "Rust magic literal candidate",
    requirements: "Review direct numeric, character and string literals in Rust syntax outside named constants and enum discriminants.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_source_checks_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_literals.rs",
        "src/rust.rs",
        "src/rust/funcs_for_literals.rs",
    ],
    source_check: source_check! {
        group: "rust_literals",
        applicability: Rust,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::review_literals(path, source).map_err(std::io::Error::other)),
        python: None,
    },
};
