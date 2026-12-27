//! Python file context.

pub(super) const RULE: super::Rule = rule! {
    number: 21,
    code: "PYTHON_SCRIPT_RESOURCE_CONTEXT",
    title: "Python file context",
    requirements: "Report file calls lacking a context manager under Ruff SIM115.",
    policy: SourceScoped,
    sources: [
        "@worktree",
        "src/funcs_for_python_scripts_cli.rs",
        "src/funcs_for_ruff.rs",
    ],
    source_check: None,
};
