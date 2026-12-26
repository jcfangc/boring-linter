//! Reasons for changing existing PostgreSQL rows.

pub(super) const RULE: super::Rule = rule! {
    number: 85,
    code: "SQL_MUTATION_REASON",
    title: "Explain changes to existing rows and their scope",
    requirements: "Explain why existing rows must change and why the affected rows and columns cannot be narrowed further. Add boring:reason[85] above the write or SQLx argument, or use a file or directory exemption.",
    policy: SourceScoped,
    sources: [
        "src/database.rs",
        "src/database/actions.rs",
        "src/database/sql_effect.rs",
        "src/database/write_clauses.rs",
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
