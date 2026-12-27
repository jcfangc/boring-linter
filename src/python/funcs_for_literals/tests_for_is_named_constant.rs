//! Require a real uppercase identifier even when the name contains separators.
use super::{Expr, Parse, is_named_constant};
const FILE: &str = "example.py";
#[test]
fn underscores_and_digits_alone_do_not_name_a_constant() {
    assert!(!is_named_constant(&Expr::parse("_123", FILE).unwrap()));
    assert!(!is_named_constant(&Expr::parse("obj.KEY", FILE).unwrap()));
}
proptest::proptest! {
    #[test]
    fn lowercase_letters_break_the_convention(name in "[A-Z][A-Z_0-9]{0,12}"){
        proptest::prop_assert!(is_named_constant(&Expr::parse(&name,FILE).unwrap()));
        let mixed=name+"x";
        proptest::prop_assert!(!is_named_constant(&Expr::parse(&mixed,FILE).unwrap()));
    }
}
