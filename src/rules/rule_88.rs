//! Direct parameter overwrites in PostgreSQL UPDATE.

pub(super) const RULE: super::Rule = rule! {
    number: 88,
    code: "SQL_UPDATE_PARAMETER_OVERWRITE",
    title: "Review parameter overwrites without an old-value check",
    requirements: "Use WHERE to check the expected old value or the expected value of a column changed in the same UPDATE. Explain why an unchecked overwrite is acceptable with boring:reason[88] above UPDATE or the SQLx argument, or use a file or directory exemption.",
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
