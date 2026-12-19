//! Rust single-field structures.

pub(super) const RULE: super::Rule = rule! {
    number: 69,
    code: "RUST_SINGLE_FIELD_STRUCT",
    title: "Rust single-field structures",
    requirements: "Explain the boundary, invariant or interoperability need for this single-field type with boring:reason[69], or remove the unnecessary wrapper.",
    policy: SourceScoped,
    sources: [
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_line_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_single_field_structs.rs",
        "src/rust/funcs_for_thin_wrappers.rs",
    ],
    source_check: source_check! {
        group: "thin_wrappers",
        applicability: Rust,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::review_thin_wrappers(path, source).map_err(std::io::Error::other)),
        python: None,
    },
};
