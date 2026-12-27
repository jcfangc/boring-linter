//! Python string match.

pub(super) const RULE: super::Rule = rule! {
    number: 7,
    code: "PYTHON_STRING_MATCH",
    title: "Python string match",
    requirements: "Review distinct unguarded string literals in one Python match above the configured threshold.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_source_checks_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/python.rs",
        "src/python/source_lines.rs",
        "src/python/funcs_for_string_matches.rs",
    ],
    source_check: source_check! {
        group: "python_strings",
        applicability: Python,
        by_default: true,
        rust: None,
        python: Some(|path, source| boring_linter::python::review_string_matches(path, source, crate::funcs_for_source_checks_cli::DEFAULT_MIN_VALUES).map_err(std::io::Error::other)),
    },
};
