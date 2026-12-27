use super::*;
#[test]
fn implementation_and_import_do_not_declare_types() {
    assert!(type_name(&syn::parse_quote!(impl Cart {})).is_none());
    assert!(
        type_name(&syn::parse_quote!(
            use store::Cart;
        ))
        .is_none()
    );
}
proptest::proptest! {
    #[test]
    fn aliases_introduce_their_own_names(name in "Alias[a-z]{1,9}") {
        let item = syn::parse_str(&format!("type {name} = u32;")).unwrap();
        assert_eq!(type_name(&item).unwrap().to_string(), name);
    }
}
