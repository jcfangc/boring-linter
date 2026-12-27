//! Python intent comment.

pub(super) const RULE: super::Rule = rule! {
    number: 18,
    code: "PYTHON_INTENT_COMMENT",
    title: "Python intent comment",
    requirements: "Review configured AST-anchored intent comment boundaries in Python.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_intent_comments_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/type_intent_boundaries.rs",
        "src/general/funcs_for_comment_intent.rs",
        "src/python.rs",
        "src/python/source_lines.rs",
        "src/python/funcs_for_intent_comments.rs",
    ],
    source_check: source_check! {
        group: "python_intent",
        applicability: Python,
        by_default: true,
        rust: None,
        python: Some(|path, source| boring_linter::python::check_intent_comments(path, source, &crate::funcs_for_intent_comments_cli::default_boundaries(false)).map_err(std::io::Error::other)),
    },
};
