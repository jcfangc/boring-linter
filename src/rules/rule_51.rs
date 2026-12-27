//! Rust mutable binding scope.

pub(super) const RULE: super::Rule = rule! {
    number: 51,
    code: "RUST_MUTABLE_SCOPE",
    title: "Rust mutable binding scope",
    requirements: "Keep mutable local bindings in the smallest possible block. Use boring:reason[51] at its closing brace or on the preceding line to explain which operations require this scope and when it could be narrowed.",
    policy: SourceScoped,
    sources: [
        "src/consts.rs",
        "@snapshot",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/funcs_for_source_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_mutable_scopes.rs",
    ],
    source_check: source_check! {
        group: "mutable_scopes",
        applicability: Rust,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::review_mutable_scopes(path, source).map_err(std::io::Error::other)),
        python: None,
    },
};
