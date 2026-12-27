//! Rust workspace crate prefix.

pub(super) const RULE: super::Rule = rule! {
    number: 45,
    code: "RUST_WORKSPACE_ROLE_PREFIX",
    title: "Rust workspace crate prefix",
    requirements: "For workspace packages under crates/<group>/, require a package name starting with <group>- followed by a name.",
    policy: SourceScoped,
    sources: [
        "src/rust_selection.rs",
        "@worktree",
        "src/rust.rs",
        "src/rust/funcs_for_cargo_metadata.rs",
        "src/rust/funcs_for_cargo_project.rs",
        "src/rust/funcs_for_workspace_roles.rs",
    ],
    source_check: None,
};
