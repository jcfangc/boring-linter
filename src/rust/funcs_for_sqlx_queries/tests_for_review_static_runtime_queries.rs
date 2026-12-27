//! The compatibility entry point exposes only static runtime calls.
use super::review_static_runtime_queries;
use std::path::Path;
const FILE: &str = "queries.rs";
const OTHER: &str = r#"fn f(){sqlx::query_unchecked!("a");sqlx::raw_sql("b");}"#;
#[test]
fn other_review_policies_are_excluded() {
    assert!(
        review_static_runtime_queries(Path::new(FILE), OTHER)
            .unwrap()
            .is_empty()
    );
}
proptest::proptest! {
    #[test]
    fn keeps_only_literal_calls(mask in proptest::collection::vec(proptest::bool::ANY,0..10)) {
        let body=mask.iter().map(|flag|if *flag {"sqlx::query(\"a\");"}else{"sqlx::query(value);"}).collect::<String>();
        let rows=review_static_runtime_queries(Path::new(FILE),&format!("fn f(){{{body}}}")).unwrap();
        assert_eq!(rows.len(),mask.iter().filter(|b|**b).count());
    }
}
