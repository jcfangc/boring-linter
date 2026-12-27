//! Stored derivation.

pub(super) const RULE: super::Rule = rule! {
    number: 59,
    code: "SQL_MATERIALIZATION",
    title: "Stored derivation",
    requirements: "Prefer a view. Use -- boring:materialization JSON at the SQL file head with name and final, or name, why, maintain, invalidate and rebuild. Use boring:reason[59] for a local exception.",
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
