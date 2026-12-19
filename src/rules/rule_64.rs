//! Rust module path overrides.

pub(super) const RULE: super::Rule = rule! {
    number: 64,
    code: "RUST_MODULE_PATH",
    title: "Rust module path overrides",
    requirements: "Remove the path attribute. Use mod name; with name.rs and place child modules under name/.",
    policy: Unavailable,
    sources: [
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/rust.rs",
        "src/rust/funcs_for_module_paths.rs",
    ],
    source_check: source_check! {
        group: "module_paths",
        applicability: Rust,
        by_default: true,
        rust: Some(boring_linter::rust::check_module_paths),
        python: None,
    },
};
