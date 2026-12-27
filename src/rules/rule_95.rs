//! Rust property test declarations per production function.

pub(super) const RULE: super::Rule = rule! {
    number: 95,
    code: "RUST_FUNCTION_PROPERTY_TEST",
    title: "Rust functions with a dedicated property test",
    requirements: "Connect the indicated tests_for_ module to the function’s module and declare an active proptest! block with a generated #[test] function. Explain an exception above the production function with boring:reason[95] or use a file or directory exemption.",
    policy: SourceScoped,
    sources: [
        "src/funcs_for_check_cli.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_line_reasons.rs",
        "src/git_worktree.rs",
        "src/rust.rs",
        "src/rust/funcs_for_cargo_metadata.rs",
        "src/rust/funcs_for_cargo_project.rs",
        "src/rust/funcs_for_database_tests.rs",
        "src/rust/funcs_for_database_tests/test_modules.rs",
        "src/rust/funcs_for_function_tests.rs",
        "src/rust/funcs_for_function_tests/declarations.rs",
        "src/rust/funcs_for_function_tests/properties.rs",
        "src/rust/funcs_for_line_comments.rs",
    ],
    source_check: None,
};
