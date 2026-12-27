//! Python tuple result.

pub(super) const RULE: super::Rule = rule! {
    number: 9,
    code: "PYTHON_RESULT_TUPLE",
    title: "Python tuple result",
    requirements: "Review explicit fixed multi-element tuple return annotations in Python module functions and direct methods.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_source_checks_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/python.rs",
        "src/python/source_lines.rs",
        "src/python/funcs_for_named_results.rs",
    ],
    source_check: source_check! {
        group: "python_results",
        applicability: Python,
        by_default: true,
        rust: None,
        python: Some(|path, source| boring_linter::python::check_result_tuples(path, source).map_err(std::io::Error::other)),
    },
};
