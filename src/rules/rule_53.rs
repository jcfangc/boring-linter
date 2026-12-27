//! Missing or inconsistent table declaration.

pub(super) const RULE: super::Rule = rule! {
    number: 53,
    code: "SQL_TABLE_DOCUMENT",
    title: "Missing or inconsistent table declaration",
    requirements: "At the SQL file head use -- boring:table {\"name\":\"t\",\"purpose\":\"...\",\"facts\":[\"id\"],\"derived\":[],\"references\":[]}. Classify every column once.",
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
