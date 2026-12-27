//! Scope of PostgreSQL locking reads.

pub(super) const RULE: super::Rule = rule! {
    number: 90,
    code: "SQL_LOCK_SCOPE",
    title: "Review the rows and tables targeted by locking reads",
    requirements: "Add a row filter in WHERE and name the lock targets with OF for multiple sources. Otherwise explain why the broader scope is needed with boring:reason[90] above the SELECT or SQLx argument, or use a file or directory exemption.",
    policy: SourceScoped,
    sources: [
        "src/consts.rs",
        "src/database.rs",
        "src/database/actions.rs",
        "src/database/funcs_for_row_filter.rs",
        "src/database/lock_scope.rs",
        "src/database/sql_effect.rs",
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
