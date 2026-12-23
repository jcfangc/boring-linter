//! Rust field ownership and encapsulation.

pub(super) const RULE: super::Rule = rule! {
    number: 78,
    code: "RUST_NESTED_FIELD_ACCESS",
    title: "Rust field encapsulation",
    requirements: "Access at most one field in a direct access chain. Let the object that owns a field manage its own state and behavior. Parentheses, borrowing, dereferencing, indexing, the try operator and single-expression blocks preserve this field depth. Explain a necessary nested field access with boring:reason[78] or a scoped exemption.",
    policy: SourceScoped,
    sources: [
        "src/funcs_for_check_cli.rs",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_line_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_field_access.rs",
        "src/rust/funcs_for_line_comments.rs",
    ],
    source_check: source_check! {
        group: "field_access",
        applicability: Rust,
        by_default: true,
        rust: Some(|path, source| boring_linter::rust::review_field_access(path, source).map_err(std::io::Error::other)),
        python: None,
    },
};
