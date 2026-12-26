//! PostgreSQL triggers and rewrite rules.

pub(super) const RULE: super::Rule = rule! {
    number: 87,
    code: "SQL_IMPLICIT_ACTION",
    title: "Explain PostgreSQL triggers and rewrite rules",
    requirements: "Explain why PostgreSQL must invoke the trigger or rewrite the statement automatically and how you limit the events and rows it covers. Add boring:reason[87] above the CREATE statement or SQLx argument, or use a file or directory exemption.",
    policy: SourceScoped,
    sources: [
        "src/database.rs",
        "src/database/actions.rs",
        "src/database/implicit_actions.rs",
        "src/database/sql_effect.rs",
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
