use super::*;
const FILE: &str = "type_cart.rs";
#[test]
fn conditional_attributes_leave_placement_unknown() {
    let module = syn::parse_quote! { #[cfg_attr(test, path="other.rs")] mod impls_for_cart {} };
    assert!(check_inline_module(Path::new(FILE), &module).is_none());
}
proptest::proptest! {
    #[test]
    fn external_children_already_respect_placement(name in "impls_for_[a-z]{1,9}|tests_for_[a-z]{1,9}") {
        let source = format!("#[cfg(test)] mod {name};");
        let module = syn::parse_str(&source).unwrap();
        assert!(check_inline_module(Path::new(FILE), &module).is_none());
    }
}
