//! Rust tuple result.

pub(super) const RULE: super::Rule = rule! {
    number: 8,
    code: "RUST_RESULT_TUPLE",
    title: "Rust tuple result",
    requirements: "Review explicitly declared multi-element Rust tuple return values and Result success payloads.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_source_checks_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/rust.rs",
        "src/rust/funcs_for_named_results.rs",
    ],
    source_check: source_check! {
        group: "rust_results",
        applicability: Rust,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::check_result_tuples(path, source).map_err(std::io::Error::other)),
        python: None,
    },
};
