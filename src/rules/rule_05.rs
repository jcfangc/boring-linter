//! Rust string match.

pub(super) const RULE: super::Rule = rule! {
    number: 5,
    code: "RUST_STRING_MATCH",
    title: "Rust string match",
    requirements: "Review distinct unguarded string literals in one Rust match above the configured threshold.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_source_checks_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/rust.rs",
        "src/rust/funcs_for_string_matches.rs",
    ],
    source_check: source_check! {
        group: "rust_strings",
        applicability: Rust,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::review_string_matches(path, source, crate::funcs_for_source_checks_cli::DEFAULT_MIN_VALUES).map_err(std::io::Error::other)),
        python: None,
    },
};
