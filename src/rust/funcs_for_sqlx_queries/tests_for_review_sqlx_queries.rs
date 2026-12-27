//! Report only explicit API paths and classify each call independently.
use super::review_sqlx_queries;
use std::path::Path;
const FILE: &str = "queries.rs";
const ALIASES: &str = r#"use sqlx as db; fn f(){db::query("a"); query("b"); other::query("c");}"#;
#[test]
fn unresolved_names_are_not_guessed() {
    assert!(
        review_sqlx_queries(Path::new(FILE), ALIASES)
            .unwrap()
            .is_empty()
    );
}
proptest::proptest! {
    #[test]
    fn source_order_and_line_numbers_survive_whitespace(padding in 0..8usize) {
        let input=format!("fn f() {{\n{}sqlx::query(\"a\");\nsqlx::query_unchecked!(\"b\");\nsqlx::raw_sql(s);}}","\n".repeat(padding));
        let rows=review_sqlx_queries(Path::new(FILE),&input).unwrap();
        assert!(rows.iter().map(|d|d.line).eq(padding+2..=padding+4));
        assert!(rows.iter().map(|d|d.rule).eq(["SQLX_STATIC_RUNTIME_QUERY","SQLX_UNCHECKED_QUERY","SQLX_RUNTIME_QUERY"]));
    }
}
