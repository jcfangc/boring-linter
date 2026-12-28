//! Path check followed by mutation.

pub(super) const RULE: super::Rule = rule! {
    number: 105,
    code: "PATH_CHECK_THEN_USE",
    title: "Path check followed by mutation",
    requirements: "Avoid checking and then reopening the same path for mutation. Use an exclusive operation or a trusted handle. Explain a reviewed exception with boring:reason[105].",
    policy: SourceScoped,
    sources: [
        "@snapshot",
        "src/funcs_for_source_scan.rs",
        "src/consts.rs",
        "src/file_operations.rs",
        "src/file_operations/python.rs",
        "src/file_operations/rust.rs",
        "src/python/source_lines.rs",
        "src/general/type_line_reasons.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/rust/funcs_for_line_comments.rs",
    ],
    source_check: source_check! {
        group: "file_operations",
        applicability: Both,
        by_default: true,
        rust: Some(boring_linter::file_operations::rust::scan),
        python: Some(boring_linter::file_operations::python::scan),
    },
};
