//! Full migration tests.

pub(super) const RULE: super::Rule = rule! {
    number: 63,
    code: "DATABASE_MIGRATION_SUITE",
    title: "Full migration tests",
    requirements: "Connect tests/migrations/tests_for_all_migrations.rs to a Cargo test target. Test rebuilding, upgrading and rerunning migrations on an isolated database. Only uncertain test wiring permits a file exemption.",
    policy: FileOnly,
    sources: [
        "src/consts.rs",
        "src/database_selection.rs",
        "@worktree",
        "src/rust.rs",
        "src/rust/funcs_for_cargo_metadata.rs",
        "src/rust/funcs_for_database_tests.rs",
        "src/rust/funcs_for_database_tests/test_modules.rs",
    ],
    source_check: None,
};
