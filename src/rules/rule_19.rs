//! Python script annotations.

pub(super) const RULE: super::Rule = rule! {
    number: 19,
    code: "PYTHON_SCRIPT_ANNOTATIONS",
    title: "Python script annotations",
    requirements: "Report missing script annotations under Ruff ANN001, ANN002, ANN003, ANN201, ANN202, ANN204, ANN205 and ANN206.",
    policy: SourceScoped,
    sources: [
        "@worktree",
        "src/funcs_for_python_scripts_cli.rs",
        "src/funcs_for_ruff.rs",
    ],
    source_check: None,
};
