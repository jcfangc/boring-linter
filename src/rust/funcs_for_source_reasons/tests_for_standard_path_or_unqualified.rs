use super::*;
#[test]
fn allow_short_and_explicit_standard_paths() {
    assert!(standard_path_or_unqualified(
        &syn::parse_quote!(Vec::new),
        2
    ));
    assert!(standard_path_or_unqualified(
        &syn::parse_quote!(::alloc::vec::Vec),
        1
    ));
    assert!(!standard_path_or_unqualified(
        &syn::parse_quote!(project::Vec),
        1
    ));
}
proptest::proptest! {
    #[test]
    fn qualification_checks_first_component(n in 1..8usize){
        let path="local::".repeat(n)+"std::vec::Vec";
        assert!(!standard_path_or_unqualified(&syn::parse_str(&path).unwrap(),1));
    }
}
