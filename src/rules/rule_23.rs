//! Python magic literal candidate.

pub(super) const RULE: super::Rule = rule! {
    number: 23,
    code: "PYTHON_MAGIC_LITERAL",
    title: "Python magic literal candidate",
    requirements: "Review direct numeric and string literals in Python syntax outside named constants, recognizable enum members, annotations and documentation strings.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_source_checks_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_literals.rs",
        "src/python.rs",
        "src/python/source_lines.rs",
        "src/python/funcs_for_literals.rs",
    ],
    source_check: source_check! {
        group: "python_literals",
        applicability: Python,
        by_default: true,
        rust: None,
        python: Some(|path, source| boring_linter::python::review_literals(path, source).map_err(std::io::Error::other)),
    },
};
