//! Only parentheses are transparent for SQL extraction.
use super::unparenthesized;
#[test]
fn references_are_not_removed() {
    let reference = syn::parse_quote!((&value));
    assert!(matches!(
        unparenthesized(&reference),
        syn::Expr::Reference(_)
    ));
}
proptest::proptest! {
    #[test]
    fn arbitrary_parenthesis_depth_preserves_path(n in 0..15usize) {
        let expr=syn::parse_str(&format!("{}value{}","(".repeat(n),")".repeat(n))).unwrap();
        assert!(matches!(unparenthesized(&expr),syn::Expr::Path(p) if p.path.is_ident("value")));
    }
}
