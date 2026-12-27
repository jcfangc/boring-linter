use super::*;
#[test]
fn trailing_comma_is_still_a_single_test_condition() {
    assert!(has_simple_test_cfg(
        &syn::parse_quote! { #[cfg(test,)] mod checks {} }
    ));
    assert!(!has_simple_test_cfg(
        &syn::parse_quote! { #[cfg(any(test))] mod checks {} }
    ));
}
proptest::proptest! {
    #[test]
    fn additional_guards_are_not_unconditional_tests(name in "flag_[a-z]{1,9}") {
        let source = format!("#[cfg(test)] #[cfg({name})] mod checks {{}}");
        assert!(!has_simple_test_cfg(&syn::parse_str(&source).unwrap()));
    }
}
