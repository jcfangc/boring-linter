//! Static SQL and Rust source pairing.

pub(super) const RULE: super::Rule = rule! {
    number: 73,
    code: "SQLX_STATIC_SQL_FILE",
    title: "Static SQL belongs in a matching SQL file.",
    requirements: "Put static SQL in a .sql file with the same directory and stem as its executing Rust file. Reference the actual companion file. Prefer checked SQLx file macros as required by the separate SQLx API rules. Explain intentional exceptions with boring:reason[73] or a scoped exemption; use a file exemption for a missing Rust counterpart.",
    policy: SourceScoped,
    sources: [
        "src/consts.rs",
        "src/database.rs",
        "src/database/operation_path.rs",
        "src/database/sql_pairing.rs",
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
