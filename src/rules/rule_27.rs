//! Rust module ownership.

pub(super) const RULE: super::Rule = rule! {
    number: 27,
    code: "RUST_OWNER_MODULE",
    title: "Rust module ownership",
    requirements: "Check named type, implementation, function, test and test-support modules against their declared Rust owners.",
    policy: SourceScoped,
    sources: [
        "src/rust_selection.rs",
        "@worktree",
        "src/general.rs",
        "src/general/type_intent_boundaries.rs",
        "src/rust.rs",
        "src/rust/funcs_for_analyzer.rs",
        "src/rust/funcs_for_cargo_metadata.rs",
        "src/rust/funcs_for_cargo_project.rs",
        "src/rust/funcs_for_database_tests.rs",
        "src/rust/funcs_for_database_tests/test_modules.rs",
        "src/rust/funcs_for_named_results.rs",
        "src/rust/funcs_for_function_tests/declarations.rs",
        "src/rust/funcs_for_owner_modules.rs",
        "src/rust/funcs_for_shared_items.rs",
    ],
    source_check: None,
};
