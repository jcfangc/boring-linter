//! Production checks exclude only declarations with a definite disabling condition.
use super::production;
#[test]
fn nested_test_only_helper_is_excluded() {
    let attr = syn::parse_quote!(#[cfg_attr(not(test),cfg_attr(all(),cfg(test)))]);
    assert!(!production(&[attr]));
}
proptest::proptest! {
    #[test]
    fn optional_guard_cannot_remove_an_obligation(feature in "[a-z]{1,12}") {
        let attr=syn::parse_quote!(#[cfg_attr(feature=#feature,cfg(test))]);
        assert!(production(&[attr]));
    }
}
