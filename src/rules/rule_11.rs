//! Python Any type.

pub(super) const RULE: super::Rule = rule! {
    number: 11,
    code: "PYTHON_ANY_TYPE",
    title: "Python Any type",
    requirements: "Verify Ruff ANN401 reports explicit Any in the project policy probe and review Ruff findings.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "scripts/check_native_policy.py",
        "@worktree",
        "src/funcs_for_native_type_policy.rs",
        "src/funcs_for_python_types_cli.rs",
        "src/funcs_for_ruff.rs",
    ],
    source_check: None,
};
