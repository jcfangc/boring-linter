//! A parameter must belong to an async SQLx test rather than a different executor.
use super::requests_database;
#[test]
fn self_does_not_supply_a_database() {
    let item = syn::parse_quote!(
        #[sqlx::test]
        async fn test(&self) {}
    );
    assert!(!requests_database(&item));
}
proptest::proptest! {
    #[test]
    fn recognition_requires_all_three_signals(runtime in "sqlx|tokio|async_std",async_fn in proptest::bool::ANY,parameter in proptest::bool::ANY) {
        let modality=if async_fn {"async"} else {""};
        let arg=if parameter {"db: Pool"} else {""};
        let source=format!("#[{runtime}::test] {modality} fn example({arg}) {{}}");
        let item=syn::parse_str(&source).unwrap();
        assert_eq!(requests_database(&item),runtime=="sqlx" && async_fn && parameter);
    }
}
