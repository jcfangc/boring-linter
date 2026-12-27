//! Loop and branch intent comments.

pub(super) const RULE: super::Rule = rule! {
    number: 81,
    code: "CONTROL_FLOW_INTENT_COMMENT",
    title: "Loop and branch intent comments",
    requirements: "Explain the purpose of each loop, decision and alternative in a standalone comment immediately above it. For an else, else-if or let-else, the first line inside its block also works. Explain the invariant or consequence rather than restating the syntax.",
    policy: SourceScoped,
    sources: [
        "@snapshot",
        "src/funcs_for_source_scan.rs",
        "src/general/funcs_for_control_comments.rs",
        "src/general/type_intent_boundaries.rs",
        "src/general/funcs_for_comment_intent.rs",
        "src/python/source_lines.rs",
        "src/python/funcs_for_control_comments.rs",
        "src/rust/funcs_for_control_comments.rs",
        "src/rust/funcs_for_line_comments.rs",
    ],
    source_check: source_check! {
        group: "control_comments",
        applicability: Both,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::check_control_comments(path, source).map_err(std::io::Error::other)),
        python: Some(|path, source| boring_linter::python::check_control_comments(path, source).map_err(std::io::Error::other)),
    },
};
