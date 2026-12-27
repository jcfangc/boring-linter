//! PostgreSQL conflict updates.

pub(super) const RULE: super::Rule = rule! {
    number: 82,
    code: "SQL_UPSERT_OVERWRITE",
    title: "PostgreSQL INSERT with ON CONFLICT DO UPDATE",
    requirements: "Append a new record or specify a conflict target with DO NOTHING to preserve existing rows. If overwriting a conflicting row is intentional, explain why with boring:reason[82] above the INSERT or SQLx argument, or use a file or directory exemption.",
    policy: SourceScoped,
    sources: [
        "src/consts.rs",
        "src/database.rs",
        "src/database/actions.rs",
        "src/database/sql_effect.rs",
        "src/database/upsert.rs",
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
