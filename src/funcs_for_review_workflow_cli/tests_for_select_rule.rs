//! Numeric selection follows the published catalog, including numbering gaps.
use super::select_rule;
#[test]
fn zero_is_not_a_rule() {
    assert!(select_rule(0).is_err());
}
proptest::proptest! {
    #[test]
    fn number_exists_exactly_when_catalogued(n in 0..150u16){
        let expected=super::RULES.iter().find(|rule|rule.number==n);
        proptest::prop_assert_eq!(select_rule(n).ok().map(|rule|rule.code),expected.map(|rule|rule.code));
    }
}
