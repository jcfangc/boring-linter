//! SQLx compile-time concatenation requires every operand to be known.
use super::macro_text;
#[test]
fn dynamic_right_branch_is_not_truncated() {
    assert!(macro_text(&syn::parse_quote!("SELECT " + ("FROM " + table))).is_none());
}
proptest::proptest! {
    #[test]
    fn grouping_does_not_change_text(a in "[a-z ]+",b in "[a-z ]+",c in "[a-z ]+") {
        let left=syn::parse_quote!((#a + #b) + #c);
        let right=syn::parse_quote!(#a + (#b + #c));
        assert_eq!(macro_text(&left),Some(format!("{a}{b}{c}")));
        assert_eq!(macro_text(&left),macro_text(&right));
    }
}
