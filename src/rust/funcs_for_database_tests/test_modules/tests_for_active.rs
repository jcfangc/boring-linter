//! Test evidence needs an unconditional route through every guard.
use super::active;
#[test]
fn optional_test_cannot_prove_coverage() {
    assert!(!active(&[syn::parse_quote!(#[cfg(feature="optional")])]));
}
proptest::proptest! {
    #[test]
    fn test_build_respects_conditional_ignore(disabled in proptest::bool::ANY) {
        let attr=syn::parse_quote!(#[cfg_attr(all(test,#disabled),ignore)]);
        assert_eq!(active(&[attr]),!disabled);
    }
}
