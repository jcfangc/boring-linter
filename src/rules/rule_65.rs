//! SQLx unchecked macros.

pub(super) const RULE: super::Rule = rule! {
    number: 65,
    code: "SQLX_UNCHECKED_QUERY",
    title: "SQLx unchecked macros",
    requirements: "Use the checked SQLx macro or explain why reduced type checking is required with boring:reason[65].",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_source_scan.rs",
        "src/funcs_for_sqlx_queries_cli.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_line_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_named_results.rs",
        "src/rust/funcs_for_sqlx_queries.rs",
    ],
    source_check: source_check! {
        group: "sqlx",
        applicability: Rust,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::review_sqlx_queries(path, source).map_err(std::io::Error::other)),
        python: None,
    },
};
