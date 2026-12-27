//! Record the declaration anchors separately from module visibility.
use super::declared;
const FIRST: usize = 1;
const PREFIX: &str = "queue_";
#[test]
fn raw_identifiers_are_normalized() {
    let sig = syn::parse_quote!(fn r#type());
    let f = declared(&sig, &[], FIRST, PREFIX, true).unwrap();
    assert_eq!(f.module, "tests_for_queue_type");
    assert_eq!(f.name, "type");
}
proptest::proptest! {
    #[test]
    fn declaration_and_enclosing_route_must_both_be_enabled(route in proptest::bool::ANY,disabled in proptest::bool::ANY,first in 1..500usize) {
        let sig=syn::parse_quote!(fn calculate());
        let attrs=[syn::parse_quote!(#[cfg_attr(test,cfg(not(#disabled)))])];
        let f=declared(&sig,&attrs,first,PREFIX,route).unwrap();
        assert_eq!(f.first,first);
        assert_eq!(f.wired,route && !disabled);
    }
}
