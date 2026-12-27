//! A dynamic fragment prevents partial SQL from being analyzed as a statement.
use super::runtime_text;
#[test]
fn unknown_concat_argument_invalidates_all_fragments() {
    assert!(runtime_text(&syn::parse_quote!(concat!("SELECT ", VALUE))).is_none());
}
proptest::proptest! {
    #[test]
    fn exact_literal_order_is_preserved(parts in proptest::collection::vec("[a-z ]{0,6}",1..8)) {
        let arguments=parts.iter().map(|s|format!("{s:?},")).collect::<String>();
        let expr=syn::parse_str(&format!("concat!({arguments})")).unwrap();
        assert_eq!(runtime_text(&expr),Some(parts.concat()));
    }
}
