use super::*;
#[test]
fn adapters_and_constructor_references_are_lazy() {
    assert!(!is_materialization_candidate(&syn::parse_quote!(
        xs.map(transform)
    )));
    assert!(!is_materialization_candidate(&syn::parse_quote!(Vec::new)));
    assert!(is_materialization_candidate(&syn::parse_quote!(
        xs.collect::<Vec<_>>()
    )));
}
proptest::proptest! {
    #[test]
    fn grouping_keeps_callee_identity(n in 0..10usize,custom in proptest::bool::ANY){
        let path=if custom{"other::Vec::new"}else{"Vec::new"};
        let expr="(".repeat(n)+path+&")".repeat(n)+"()";
        assert_eq!(is_materialization_candidate(&syn::parse_str(&expr).unwrap()),!custom);
    }
}
