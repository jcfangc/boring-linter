//! Standard SQLx Cargo runner registration and source integrity.
pub(super) const RULE: super::Rule = rule! {
    number: 97,
    code: "SQLX_CARGO_RUNNER",
    title: "Standard SQLx Cargo test runner",
    requirements: "Run boring init --rule 97 to create missing standard files. Keep custom runners intact and document their isolation and cleanup with boring exempt 97 --repository --reason <reason>.",
    policy: RepositoryOnly,
    sources: [
        "src/consts.rs",
        "src/database_selection.rs",
        "@worktree",
        "src/runner_check.rs",
        "src/rust.rs",
        "src/rust/funcs_for_cargo_metadata.rs",
        "src/rust/funcs_for_database_tests.rs",
        "templates/cargo_config.toml",
        "templates/cargo_runner.py",
    ],
    source_check: None,
    init: crate::funcs_for_init::install_runner,
};
