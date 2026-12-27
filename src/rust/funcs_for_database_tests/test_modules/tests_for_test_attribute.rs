//! Match supported runtime test markers without accepting similarly named paths.
use super::test_attribute;
#[test]
fn bare_test_disallows_arguments() {
    assert!(test_attribute(&syn::parse_quote!(#[test])));
    assert!(!test_attribute(&syn::parse_quote!(#[test(fake)])));
}
proptest::proptest! {
    #[test]
    fn supported_runtime_needs_exactly_one_test_segment(runtime in "sqlx|tokio|async_std|other",nested in proptest::bool::ANY) {
        use syn::parse::Parser;
        let extra=if nested {"extra::"} else {""};
        let text=format!("#[{runtime}::{extra}test]");
        let attrs=syn::Attribute::parse_outer.parse_str(&text).unwrap();
        assert_eq!(test_attribute(&attrs[0]),!nested && runtime!="other");
    }
}
