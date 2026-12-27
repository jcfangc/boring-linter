//! File references and bound parameter strings cannot become SQL literals.
use super::sqlx_literals;
const FILE: &str = r#"fn f(){sqlx::query_file!("q.sql","bind");}"#;
#[test]
fn excludes_filenames_and_binds() {
    assert!(sqlx_literals(FILE).unwrap().is_empty());
}
proptest::proptest! {
    #[test]
    fn literal_decoding_preserves_text_and_line(sql in "[a-z ']{1,40}",padding in 0..10usize) {
        let input=format!("fn f(){{sqlx::query!(\n{}{sql:?},\"ignore\");}}","\n".repeat(padding));
        assert_eq!(sqlx_literals(&input).unwrap(),[(padding+2,sql)]);
    }
}
