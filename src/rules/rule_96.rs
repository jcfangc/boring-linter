//! Per-test SQLx database provisioning.
pub(super) const RULE: super::Rule = rule! {
    number: 96,
    code: "SQLX_TEST_DATABASE",
    title: "Database integration tests request a dedicated SQLx database",
    requirements: "Use #[sqlx::test] on an async test with a database parameter such as pool: sqlx::PgPool. A zero-argument test does not request a database. Explain an alternative isolation strategy with boring:reason[96] above the test or a file or directory exemption.",
    policy: SourceScoped,
    sources: [
        "src/consts.rs",
        "@snapshot",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_line_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_database_tests.rs",
        "src/rust/funcs_for_database_tests/isolation.rs",
        "src/rust/funcs_for_database_tests/test_modules.rs",
        "src/rust/funcs_for_line_comments.rs",
    ],
    source_check: source_check! {
        group: "sqlx_test_database",
        applicability: Rust,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::DatabaseTestReview::isolation(path, source).map_err(std::io::Error::other)),
        python: None,
    },
};
