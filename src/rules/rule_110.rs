//! Effective source line count.

pub(super) const RULE: super::Rule = rule! {
    number: 110,
    code: "LENGTH",
    title: "Effective source line count",
    requirements: "Review a file above 400 effective code lines. Above 500, consider splitting it by responsibility. Count nonblank lines containing code, excluding comments and Python docstrings. Explain an intentional exception in the file header.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_source_checks_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/consts.rs",
        "src/general.rs",
        "src/general/funcs_for_effective_lines.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/rust.rs",
        "src/rust/funcs_for_effective_lines.rs",
        "src/python.rs",
        "src/python/source_lines.rs",
        "src/python/funcs_for_effective_lines.rs",
    ],
    source_check: source_check! {
        group: "effective_lines",
        applicability: Both,
        by_default: true,
        rust: Some(boring_linter::rust::review_effective_lines),
        python: Some(|path, source| boring_linter::python::review_effective_lines(path, source).map_err(std::io::Error::other)),
    },
};
