//! PostgreSQL UPDATE calculations that read the value they replace.

pub(super) const RULE: super::Rule = rule! {
    number: 89,
    code: "SQL_UPDATE_UNGUARDED_CALCULATION",
    title: "Review in-place calculations without a column check",
    requirements: "Constrain the column used in the calculation in this UPDATE's WHERE clause. Explain why the calculation needs no such check with boring:reason[89] above UPDATE or the SQLx argument, or use a file or directory exemption.",
    policy: SourceScoped,
    sources: [
        "src/database.rs",
        "src/database/actions.rs",
        "src/database/sql_effect.rs",
        "src/database/update_evidence.rs",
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
