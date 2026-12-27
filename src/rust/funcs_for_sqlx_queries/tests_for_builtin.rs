//! Accept standard macro paths but not functions or third-party namesakes.
use super::builtin;
const NAME: &str = "concat";
#[test]
fn a_function_is_not_a_macro() {
    assert!(builtin(&syn::parse_quote!(concat("a")), NAME).is_none());
}
proptest::proptest! {
    #[test]
    fn only_unqualified_or_standard_roots_are_supported(prefix in "(std::|core::|other::|std::extra::)?") {
        let expression=syn::parse_str(&format!("{prefix}concat!(\"a\")")).unwrap();
        assert_eq!(builtin(&expression,NAME).is_some(),matches!(prefix.as_str(),""|"std::"|"core::"));
    }
}
