//! Rust borrowed parameters.

pub(super) const RULE: super::Rule = rule! {
    number: 50,
    code: "RUST_BORROW_PARAMETER",
    title: "Rust borrowed parameters",
    requirements: "Prefer references for Rust parameters unless their types implement Copy. Review by-value candidates and record a reason with boring:reason[50] when appropriate.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "src/consts.rs",
        "@snapshot",
        "src/funcs_for_source_checks_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_line_reasons.rs",
        "src/general/funcs_for_source_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_named_results.rs",
        "src/rust/funcs_for_source_reasons.rs",
    ],
    source_check: source_check! {
        group: "borrowing",
        applicability: Rust,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::review_source(path, source, boring_linter::general::SourceReview::BorrowParameters).map_err(std::io::Error::other)),
        python: None,
    },
};
