//! Rust forwarding functions.

pub(super) const RULE: super::Rule = rule! {
    number: 68,
    code: "RUST_FORWARDING_FUNCTION",
    title: "Rust forwarding functions",
    requirements: "Review the need for this forwarding function. Remove redundant indirection or explain its role with boring:reason[68].",
    policy: SourceScoped,
    sources: [
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_line_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_forwarding.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_thin_wrappers.rs",
    ],
    source_check: source_check! {
        group: "thin_wrappers",
        applicability: Rust,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::review_thin_wrappers(path, source).map_err(std::io::Error::other)),
        python: None,
    },
};
