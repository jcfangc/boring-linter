//! Explicit targets for PostgreSQL conflicts that skip an insert.

pub(super) const RULE: super::Rule = rule! {
    number: 93,
    code: "SQL_UNTARGETED_DO_NOTHING",
    title: "PostgreSQL ON CONFLICT DO NOTHING without a target",
    requirements: "Specify the intended columns or a named constraint with ON CONFLICT (columns) DO NOTHING or ON CONFLICT ON CONSTRAINT name DO NOTHING. If every applicable conflict should skip the insert, explain why with boring:reason[93] above the INSERT or SQLx argument, or use a file or directory exemption.",
    policy: SourceScoped,
    sources: [
        "src/database.rs",
        "src/database/actions.rs",
        "src/database/sql_effect.rs",
        "src/database/upsert.rs",
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_line_reasons.rs",
        "src/git_worktree.rs",
        "src/rust.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_named_results.rs",
        "src/rust/funcs_for_sqlx_queries.rs",
    ],
    source_check: None,
};
