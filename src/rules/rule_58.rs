//! Transaction, locking read or read before write.

pub(super) const RULE: super::Rule = rule! {
    number: 58,
    code: "SQL_ATOMIC_OPERATION",
    title: "Transaction, locking read or read before write",
    requirements: "Prefer a conditional write when sufficient. Explain which invariant needs coordination and why the transaction or lock scope cannot be narrowed. Use boring:reason[58] above the reported line.",
    policy: SourceScoped,
    sources: [
        "src/consts.rs",
        "src/database.rs",
        "src/database/read_scope.rs",
        "src/database/funcs_for_relation_key.rs",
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
