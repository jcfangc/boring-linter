//! Database tests belong to development and CI.

pub(super) const RULE: super::Rule = rule! {
    number: 67,
    code: "DATABASE_TEST_ISOLATION",
    title: "Database tests belong to development and CI.",
    requirements: "Development or CI must provision the test database, run tests and clean up on success or failure. Keep test data and credentials separate from development and production. Deploy may gate on results but must not run tests or manage their database. Record how the project enforces this with exempt 67 --repository --reason.",
    policy: RepositoryOnly,
    sources: [
        "src/database.rs",
        "src/database/columns.rs",
        "src/database/document.rs",
        "src/database/queries.rs",
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_intent_boundaries.rs",
        "src/general/type_line_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_cargo_metadata.rs",
        "src/rust/funcs_for_database_tests.rs",
        "src/rust/funcs_for_database_tests/test_modules.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_named_results.rs",
        "src/rust/funcs_for_sqlx_queries.rs",
    ],
    source_check: None,
};
