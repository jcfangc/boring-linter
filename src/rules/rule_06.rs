//! Control flow nesting.

pub(super) const RULE: super::Rule = rule! {
    number: 6,
    code: "NESTING_DEPTH",
    title: "Control flow nesting",
    requirements: "Review Rust and Python control flow above the configured nesting depth.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_nesting_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_nesting.rs",
        "src/python.rs",
        "src/python/source_lines.rs",
        "src/python/funcs_for_nesting.rs",
        "src/rust.rs",
        "src/rust/funcs_for_nesting.rs",
    ],
    source_check: source_check! {
        group: "nesting",
        applicability: Both,
        by_default: false,
        rust: Some(crate::funcs_for_nesting_cli::default_source_nesting),
        python: Some(crate::funcs_for_nesting_cli::default_source_nesting),
    },
};
