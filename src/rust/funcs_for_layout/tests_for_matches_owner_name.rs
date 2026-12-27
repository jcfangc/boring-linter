use super::*;
#[test]
fn acronyms_follow_snake_case_but_underscores_do_not_define_pascal_case() {
    assert!(matches_owner_name(
        &syn::parse_quote!(HTTPClient),
        "http_client"
    ));
    assert!(!matches_owner_name(
        &syn::parse_quote!(HTTP_Client),
        "http_client"
    ));
}
proptest::proptest! {
    #[test]
    fn raw_pascal_owner_retains_name(suffix in "[a-z]{1,8}") {
        let name = syn::parse_str(&format!("r#ItemB{suffix}")).unwrap();
        assert!(matches_owner_name(&name, &format!("item_b{suffix}")));
    }
}
