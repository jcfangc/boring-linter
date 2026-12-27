//! Database operation tests.

pub(super) const RULE: super::Rule = rule! {
    number: 61,
    code: "DATABASE_OPERATION_TEST",
    title: "Database operation tests",
    requirements: "Mirror each query or mutation in tests/databases/<kind>/<relations>/tests_for_<operation>.rs. An operation can be a SQL file, a Rust file or both with the same stem in the same directory. Connect the test file to a Cargo test target and declare a non-ignored test. Only uncertain test wiring permits a file exemption.",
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
