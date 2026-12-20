//! Schema changes belong in versioned migrations.

pub(super) const RULE: super::Rule = rule! {
    number: 77,
    code: "SQL_SCHEMA_MIGRATION",
    title: "Database schema changes belong in migrations",
    requirements: "Put explicit schema-object changes in versioned SQL files directly under migrations/. Explain necessary runtime schema changes or temporary tables with boring:reason[77] or a scoped exemption.",
    policy: SourceScoped,
    sources: [
        "src/database.rs",
        "src/database/migration_structure.rs",
        "src/database/sql_effect.rs",
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/git_worktree.rs",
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
