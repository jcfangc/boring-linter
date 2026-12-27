//! Multiple operations changing the same column.

pub(super) const RULE: super::Rule = rule! {
    number: 91,
    code: "SQL_SHARED_COLUMN_WRITE",
    title: "Multiple operations update the same column",
    requirements: "Prefer a single owner or independent records. If distinct operations must update this column, explain how their writes are coordinated with boring:reason[91] above the write or SQLx argument, or use a file or directory exemption.",
    policy: SourceScoped,
    sources: [
        "src/consts.rs",
        "src/database.rs",
        "src/database/funcs_for_relation_key.rs",
        "src/database/actions.rs",
        "src/database/operation_path.rs",
        "src/database/shared_writes.rs",
        "src/database/sql_effect.rs",
        "src/database/update_evidence.rs",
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
