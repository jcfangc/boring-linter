//! Individual migration tests.

pub(super) const RULE: super::Rule = rule! {
    number: 62,
    code: "DATABASE_MIGRATION_TEST",
    title: "Individual migration tests",
    requirements: "Provide a dedicated tests/migrations/tests_for_<version>_<name>.rs for each migration. Connect it to a Cargo test target and test its effect on existing data. Only uncertain test wiring permits a file exemption.",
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
