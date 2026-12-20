//! Shared code responsibility and placement.

pub(super) const RULE: super::Rule = rule! {
    number: 74,
    code: "SHARED_CODE_RESPONSIBILITY",
    title: "Shared code responsibility and placement",
    requirements: "Document in the applicable AGENTS.md that shared modules and directories are named by their concrete responsibility and placed at the nearest common ancestor of their users. Keep ownership and purpose explicit. Confirm the project convention and record it with exempt 74 --repository --reason.",
    policy: RepositoryOnly,
    sources: [
        "src/funcs_for_check_cli.rs",
    ],
    source_check: None,
};
