//! A subscript or field assignment cannot declare an enum member.
use super::{Expr, Parse, is_simple_name};
const FILE: &str = "example.py";
#[test]
fn indexed_target_is_not_a_name() {
    assert!(!is_simple_name(&Expr::parse("items[key]", FILE).unwrap()));
}
proptest::proptest! {
    #[test]
    fn qualification_changes_the_target_kind(name in "key_[a-z]{1,10}"){
        proptest::prop_assert!(is_simple_name(&Expr::parse(&name,FILE).unwrap()));
        let field="self.".to_owned()+&name;
        proptest::prop_assert!(!is_simple_name(&Expr::parse(&field,FILE).unwrap()));
    }
}
