//! Rust owner declaration.

pub(super) const RULE: super::Rule = rule! {
    number: 12,
    code: "RUST_TYPE_OWNER",
    title: "Rust owner declaration",
    requirements: "Require a corresponding visible PascalCase type in an explicitly named type owner file.",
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
        group: "layout",
        applicability: Owner,
        by_default: true,
        rust: Some(boring_linter::rust::check_owner_layout),
        python: None,
    },
};
