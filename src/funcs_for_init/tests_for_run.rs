//! Unsupported requests must never expand to all initializers.
use super::*;
#[test]
fn no_initializer_for_rule_zero() {
    assert!(
        run(Some(0))
            .unwrap_err()
            .to_string()
            .contains("no initializer")
    );
}
proptest::proptest! {
    #[test]
    fn absent_rule_numbers_reject_before_git(number in 50000u16..=u16::MAX){
        proptest::prop_assume!(crate::rules::by_number(number).is_none());
        assert_eq!(run(Some(number)).unwrap_err().to_string(),"The selected rule has no initializer");
    }
}
