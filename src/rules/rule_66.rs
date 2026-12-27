//! SQLx runtime SQL and query builders.

pub(super) const RULE: super::Rule = rule! {
    number: 66,
    code: "SQLX_RUNTIME_QUERY",
    title: "SQLx runtime SQL and query builders",
    requirements: "Prefer a checked SQLx query macro. Explain why SQL must be built or supplied at runtime with boring:reason[66].",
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
