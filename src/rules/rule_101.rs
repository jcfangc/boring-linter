//! Exclusive file creation.

pub(super) const RULE: super::Rule = rule! {
    number: 101,
    code: "NONEXCLUSIVE_CREATION",
    title: "Exclusive file creation",
    requirements: "Create new files with File::create_new, create_new(true), Python mode x or O_CREAT | O_EXCL. For existing files, omit creation flags. Do not fall back to modification on collision.",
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
