//! Container materialization.

pub(super) const RULE: super::Rule = rule! {
    number: 24,
    code: "MATERIALIZATION_REVIEW",
    title: "Container materialization",
    requirements: "Use lazy iteration by default. For recognizable materialization, explain why the complete collection or reusable buffer is necessary, how it is used, and what limits memory growth.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "src/consts.rs",
        "@snapshot",
        "src/funcs_for_source_checks_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_line_reasons.rs",
        "src/general/funcs_for_source_reasons.rs",
        "src/python.rs",
        "src/python/source_lines.rs",
        "src/python/funcs_for_source_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_named_results.rs",
        "src/rust/funcs_for_source_reasons.rs",
    ],
    source_check: source_check! {
        group: "loops",
        applicability: Both,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::review_source(path, source, boring_linter::general::SourceReview::Loops).map_err(std::io::Error::other)),
        python: Some(|path, source| boring_linter::python::review_source(path, source, boring_linter::general::SourceReview::Loops).map_err(std::io::Error::other)),
    },
};
