//! Silenced write and sync failures.

pub(super) const RULE: super::Rule = rule! {
    number: 104,
    code: "IGNORED_WRITE_FAILURE",
    title: "Silenced write and sync failures",
    requirements: "Propagate write, flush and sync failures before reporting success.",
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
