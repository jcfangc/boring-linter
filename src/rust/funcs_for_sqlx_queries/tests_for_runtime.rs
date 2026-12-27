//! A builder prefix does not establish a complete SQL statement.
use super::Scan;
#[test]
fn builder_fragment_is_opaque() {
    let mut scan = Scan::default();
    scan.runtime(&syn::parse_quote!(sqlx::QueryBuilder::new("SELECT ")));
    let sources = scan.sources;
    assert!(sources.opaque && sources.literals.is_empty());
    // boring:reason[51] Observe the source evidence produced by the single call.
}
proptest::proptest! {
    #[test]
    fn raw_statements_are_visible_but_always_reviewed_as_runtime(sql in "[a-z]+") {
        let mut scan=Scan::default();
        scan.runtime(&syn::parse_quote!(sqlx::raw_sql(#sql)));
        assert_eq!(scan.sources.literals[0].1,sql);
        assert_eq!(scan.sites[0].review.number,66);
    }
}
