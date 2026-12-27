use super::*;
#[test]
fn distinguish_custom_qualified_macros() {
    assert!(vec_macro(&syn::parse_quote!(::std::vec![1])));
    assert!(!vec_macro(&syn::parse_quote!(project::vec![1])));
}
proptest::proptest! {
    #[test]
    fn unrelated_namespace_does_not_count(n in 1..8usize){
        let path="project::".repeat(n)+"vec![]";
        assert!(!vec_macro(&syn::parse_str(&path).unwrap()));
    }
}
