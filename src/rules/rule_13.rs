//! Rust test module.

pub(super) const RULE: super::Rule = rule! {
    number: 13,
    code: "RUST_TEST_MODULE",
    title: "Rust test module",
    requirements: "Report visible inline test modules guarded by #[cfg(test)] in every Rust source. Place each tests_for_<function> body in its own child file and leave a module declaration in its parent.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_rust_layout_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/rust.rs",
        "src/rust/funcs_for_layout.rs",
    ],
    source_check: source_check! {
        group: "test_modules",
        applicability: Rust,
        by_default: true,
        rust: Some(boring_linter::rust::check_test_modules),
        python: None,
    },
};
