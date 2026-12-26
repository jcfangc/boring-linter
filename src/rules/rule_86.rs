//! Explicit materialization of PostgreSQL query results.

pub(super) const RULE: super::Rule = rule! {
    number: 86,
    code: "SQL_QUERY_MATERIALIZATION",
    title: "Explain explicit materialization of PostgreSQL query results",
    requirements: "Explain why the query result must be stored or reused. Add boring:reason[86] above the CTE name, CREATE TABLE AS, SELECT INTO or SQLx argument, or use a file or directory exemption.",
    policy: SourceScoped,
    sources: [
        "src/database.rs",
        "src/database/actions.rs",
        "src/database/query_materialization.rs",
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
