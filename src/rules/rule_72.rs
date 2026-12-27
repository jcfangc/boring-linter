//! Native test entry point for SQLx projects.

pub(super) const RULE: super::Rule = rule! {
    number: 72,
    code: "SQLX_TEST_ENTRYPOINT",
    title: "SQLx database tests run through Cargo.",
    requirements: "Make cargo test --workspace sufficient to run database integration tests. Prefer a Cargo target runner that provisions temporary Podman databases only for database test targets. Keep SQLx compilation independent of live database access. Reuse an isolated CI-provided service when appropriate and clean up owned resources on success or failure. Preserve ordinary test execution and test exit codes. Record the implemented lifecycle with exempt 72 --repository --reason.",
    policy: RepositoryOnly,
    sources: [
        "src/database_selection.rs",
        "@reminders",
        "src/rust.rs",
        "src/rust/funcs_for_cargo_metadata.rs",
        "src/rust/funcs_for_database_tests.rs",
    ],
    source_check: None,
};
