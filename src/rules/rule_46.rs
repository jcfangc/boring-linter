//! Rust shared constant location.

pub(super) const RULE: super::Rule = rule! {
    number: 46,
    code: "RUST_SHARED_CONST_LOCATION",
    title: "Rust shared constant location",
    requirements: "Place constants used by at least two modules in the entry-level consts.rs.",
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
