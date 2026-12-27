use super::*;
const FILE: &str = "type_cart.rs";
const OWNER: &str = "cart";
#[test]
fn macro_definition_is_not_an_invocation() {
    let file = syn::parse_quote! { macro_rules! cart { () => {} } };
    let row = check_owner_name(Path::new(FILE), OWNER, &file).unwrap();
    assert_eq!(row.rule, "RUST_TYPE_OWNER");
}
proptest::proptest! {
    #[test]
    fn top_level_invocations_can_generate_owner(name in "make_[a-z]{1,8}") {
        let source = format!("{name}!();");
        let file = syn::parse_file(&source).unwrap();
        assert!(check_owner_name(Path::new(FILE), OWNER, &file).is_none());
    }
}
