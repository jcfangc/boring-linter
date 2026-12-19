//! Python variable annotation.

pub(super) const RULE: super::Rule = rule! {
    number: 31,
    code: "PYTHON_SCRIPT_VARIABLE_ANNOTATION",
    title: "Python variable annotation",
    requirements: "Annotate new variables in simple assignments in engineering scripts.",
    policy: SourceScoped,
    sources: [
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_script_reuse.rs",
        "src/python.rs",
        "src/python/funcs_for_variable_annotations.rs",
    ],
    source_check: None,
};
