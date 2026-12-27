//! SQLx offline metadata generation and verification.

pub(super) const RULE: super::Rule = rule! {
    number: 76,
    code: "SQLX_OFFLINE_WORKFLOW",
    title: "SQLx metadata generation and verification",
    requirements: "Document a project-owned workflow in the applicable AGENTS.md to provision an isolated migrated database, regenerate SQLx metadata with cargo sqlx prepare --workspace -- --all-targets for supported feature configurations, verify it with cargo sqlx prepare --check --workspace -- --all-targets, and validate offline compilation with SQLX_OFFLINE=true. Clean up owned test resources. Confirm the workflow with exempt 76 --repository --reason.",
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
