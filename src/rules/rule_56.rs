//! Declared reference without an explicit foreign key.

pub(super) const RULE: super::Rule = rule! {
    number: 56,
    code: "SQL_FOREIGN_KEY",
    title: "Declared reference without an explicit foreign key",
    requirements: "Declare REFERENCES or a foreign key, or explain why this identifier is independent or constrained elsewhere. Use boring:reason[56] above the reported line.",
    policy: SourceScoped,
    sources: [
        "src/consts.rs",
        "src/database.rs",
        "src/database/columns.rs",
        "src/database/document.rs",
        "src/database/queries.rs",
        "@snapshot",
        "src/funcs_for_source_scan.rs",
        "src/general.rs",
        "src/general/funcs_for_reason_number.rs",
        "src/general/type_intent_boundaries.rs",
        "src/general/type_line_reasons.rs",
        "src/rust.rs",
        "src/rust/funcs_for_line_comments.rs",
        "src/rust/funcs_for_named_results.rs",
        "src/rust/funcs_for_sqlx_queries.rs",
    ],
    source_check: None,
};
