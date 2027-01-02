//! Python type suppression directives.

pub(super) const RULE: super::Rule = rule! {
    number: 109,
    code: "PYTHON_TYPE_IGNORE",
    title: "Python type suppression directives",
    requirements: "Review each Python type: ignore or pyright: ignore directive. Correct the type or explain the specific boundary on the preceding line.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_source_checks_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/consts.rs",
        "src/general.rs",
        "src/general/type_line_reasons.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/python.rs",
        "src/python/source_lines.rs",
        "src/python/funcs_for_type_ignores.rs",
    ],
    source_check: source_check! {
        group: "type_ignores",
        applicability: Python,
        by_default: true,
        rust: None,
        python: Some(|path, source| boring_linter::python::review_type_ignores(path, source).map_err(std::io::Error::other)),
    },
};
