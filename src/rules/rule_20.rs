//! Python subprocess check argument.

pub(super) const RULE: super::Rule = rule! {
    number: 20,
    code: "PYTHON_SCRIPT_SUBPROCESS_CHECK",
    title: "Python subprocess check argument",
    requirements: "Require literal check=True or literal check=False assigned to a name immediately followed by its check_returncode() call.",
    policy: SourceScoped,
    sources: [
        "@worktree",
        "src/funcs_for_python_scripts_cli.rs",
        "src/funcs_for_ruff.rs",
        "src/funcs_for_python_scripts_cli/funcs_for_subprocess.rs",
    ],
    source_check: None,
};
