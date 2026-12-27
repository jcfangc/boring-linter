//! Returned rows from PostgreSQL business operations.

pub(super) const RULE: super::Rule = rule! {
    number: 84,
    code: "SQL_WRITE_RETURNING",
    title: "RETURNING on UPDATE and DELETE in database operations",
    requirements: "This write does not return modified rows. Use RETURNING when the caller needs them. If the affected row count or successful execution is sufficient, explain why with boring:reason[84] or a scoped exemption.",
    policy: SourceScoped,
    sources: [
        "src/consts.rs",
        "src/database.rs",
        "src/database/actions.rs",
        "src/database/operation_path.rs",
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
