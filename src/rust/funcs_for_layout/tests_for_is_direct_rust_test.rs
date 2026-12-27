use super::*;
#[test]
fn native_test_is_visible_but_qualified_attribute_is_unknown() {
    assert!(is_direct_rust_test(
        &syn::parse_quote! { #[test] fn runs() {} }
    ));
    assert!(!is_direct_rust_test(
        &syn::parse_quote! { #[other::test] fn runs() {} }
    ));
}
proptest::proptest! {
    #[test]
    fn helper_name_alone_does_not_make_a_test(name in "test_[a-z]{1,10}") {
        let source = format!("fn {name}() {{}}");
        assert!(!is_direct_rust_test(&syn::parse_str(&source).unwrap()));
    }
}
