//! Tracked SQLx offline query metadata.

pub(super) const RULE: super::Rule = rule! {
    number: 75,
    code: "SQLX_OFFLINE_METADATA",
    title: "SQLx offline metadata completeness",
    requirements: "Keep matching SQLx query metadata for every statically visible SQLx query macro in the tracked workspace-root .sqlx directory. Regenerate it with cargo sqlx prepare --workspace -- --all-targets for all supported feature configurations. Explain intentional exceptions with boring:reason[75] or a scoped exemption.",
    policy: SourceScoped,
    sources: [
        "src/database.rs",
        "src/database/operation_path.rs",
        "src/database/sqlx_offline.rs",
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/git_worktree.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_line_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_sqlx_queries.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_named_results.rs",
    ],
    source_check: None,
};
