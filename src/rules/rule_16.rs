//! Static SQL in runtime SQLx calls.

pub(super) const RULE: super::Rule = rule! {
    number: 16,
    code: "SQLX_STATIC_RUNTIME_QUERY",
    title: "Static SQL in runtime SQLx calls",
    requirements: "Prefer a checked SQLx query! or query_file! family macro. Explain why this static SQL needs a runtime call with boring:reason[16].",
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
