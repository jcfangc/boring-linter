//! Native SQLx migration source validation.

pub(super) const RULE: super::Rule = rule! {
    number: 79,
    code: "SQLX_MIGRATION_SOURCE_VALIDATION",
    title: "Validate migrations with the project's SQLx API",
    requirements: "Document and implement an offline Cargo migration test using the project's own SQLx MigrationSource or Migrator::new API. Verify all intended files are resolved, version identities are unique under the native reversible migration conventions, and new resolved versions exceed the largest frozen version from the same Git baseline used by rule 80. Generate new migrations with SQLx CLI, preferably using timestamps. Confirm the test with exempt 79 --repository --reason.",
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
