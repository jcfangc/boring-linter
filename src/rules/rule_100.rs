//! Silenced deletion failures.

pub(super) const RULE: super::Rule = rule! {
    number: 100,
    code: "IGNORED_DELETION_FAILURE",
    title: "Silenced deletion failures",
    requirements: "Propagate deletion errors. Never ignore cleanup failures or continue as if removal succeeded.",
    policy: Unavailable,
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
