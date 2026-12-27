//! Decode Rust string literals while excluding byte strings.
use super::literal;
#[test]
fn byte_strings_are_not_sql_text() {
    assert!(literal(&syn::parse_quote!(b"SELECT")).is_none());
}
proptest::proptest! {
    #[test]
    fn string_round_trip(text in ".{0,36}") {
        assert_eq!(literal(&syn::parse_quote!(#text)),Some(text));
    }
}
