use super::*;
#[test]
fn qualified_paths_do_not_match_simple_names() {
    assert!(!attribute_named(
        &syn::parse_quote! { #[tools::cfg] },
        "cfg"
    ));
}
proptest::proptest! {
    #[test]
    fn raw_prefix_does_not_change_identity(name in "attr_[a-z]{1,9}") {
        let source = format!("#[r#{name}] fn f() {{}}");
        let item: syn::ItemFn = syn::parse_str(&source).unwrap();
        assert!(attribute_named(&item.attrs[0], &name));
    }
}
