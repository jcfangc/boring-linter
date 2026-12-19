//! Database operation kind.

pub(super) const RULE: super::Rule = rule! {
    number: 70,
    code: "SQL_OPERATION_KIND",
    title: "Database operation kind",
    requirements: "Place operations with explicit SQL writes under databases/mutation and read operations under databases/query. Explain an intentionally different classification with boring:reason[70].",
    policy: SourceScoped,
    sources: [
        "src/database.rs",
        "src/database/columns.rs",
        "src/database/document.rs",
        "src/database/operation_kind.rs",
        "src/database/operation_path.rs",
        "src/database/queries.rs",
        "src/database/sql_effect.rs",
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_intent_boundaries.rs",
        "src/general/type_line_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_named_results.rs",
        "src/rust/funcs_for_sqlx_queries.rs",
    ],
    source_check: None,
};
