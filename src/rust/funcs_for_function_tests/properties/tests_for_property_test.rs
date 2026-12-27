//! A qualified macro must come from the expected crate.
use super::property_test;
#[test]
fn unrelated_macro_of_the_same_name_is_not_evidence() {
    let item = syn::parse_quote!(other::proptest! { #[test] fn check(n in 0..3) {} });
    assert!(!property_test(&item));
}
proptest::proptest! {
    #[test]
    fn only_supported_depths_and_enabled_invocations_count(depth in 0..6usize, active in proptest::bool::ANY) {
        let prefix="proptest::".repeat(depth);
        let input=format!("#[cfg({active})] {prefix}proptest! {{ #[test] fn check(n in 0..5) {{}} }}");
        assert_eq!(property_test(&syn::parse_str(&input).unwrap()),active && depth<2);
    }
}
