//! Python subprocess check argument.

pub(super) const RULE: super::Rule = rule! {
    number: 20,
    code: "PYTHON_SCRIPT_SUBPROCESS_CHECK",
    title: "Python subprocess check argument",
    requirements: "Report subprocess.run calls missing an explicit check argument under Ruff PLW1510.",
    policy: SourceScoped,
    sources: [
        "@worktree",
        "src/funcs_for_python_scripts_cli.rs",
        "src/funcs_for_ruff.rs",
    ],
    source_check: None,
};
