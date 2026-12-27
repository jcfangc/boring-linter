use super::member_name;
#[test]
fn raw_identifiers_keep_prefix() {
    assert_eq!(member_name(&syn::parse_quote!(r#type)), "r#type");
}
proptest::proptest! {
    #[test]
    fn tuple_indices_are_decimal(index in 0u32..10000) {
        let member = syn::Member::Unnamed(syn::Index::from(index as usize));
        assert_eq!(member_name(&member), index.to_string());
    }
}
