//! Row filters on PostgreSQL UPDATE and DELETE statements.

pub(super) const RULE: super::Rule = rule! {
    number: 83,
    code: "SQL_WRITE_FILTER",
    title: "Row filters for UPDATE and DELETE",
    requirements: "Give each UPDATE and DELETE its own WHERE clause limiting the intended rows. Explain an intentional unfiltered write, including WHERE TRUE, with boring:reason[83] or a scoped exemption.",
    policy: SourceScoped,
    sources: [
        "src/consts.rs",
        "src/database.rs",
        "src/database/actions.rs",
        "src/database/funcs_for_row_filter.rs",
        "src/database/sql_effect.rs",
        "src/database/write_clauses.rs",
        "@snapshot",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_line_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_named_results.rs",
        "src/rust/funcs_for_sqlx_queries.rs",
    ],
    source_check: None,
};
