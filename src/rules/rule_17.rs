//! Rust intent comment.

pub(super) const RULE: super::Rule = rule! {
    number: 17,
    code: "RUST_INTENT_COMMENT",
    title: "Rust intent comment",
    requirements: "Review configured AST-anchored intent comment boundaries in Rust.",
    policy: SourceScoped,
    sources: [
        "src/source_selection.rs",
        "@snapshot",
        "src/funcs_for_intent_comments_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/type_intent_boundaries.rs",
        "src/rust.rs",
        "src/rust/funcs_for_intent_comments.rs",
    ],
    source_check: source_check! {
        group: "rust_intent",
        applicability: Rust,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::check_intent_comments(path, source, &crate::funcs_for_intent_comments_cli::default_boundaries(true)).map_err(std::io::Error::other)),
        python: None,
    },
};
