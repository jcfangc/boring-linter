//! The default policy applies only when the list is empty.
use super::*;
#[test]
fn explicit_nesting_is_opt_in() {
    assert!(!enabled(crate::rules::by_number(6).unwrap(), &[]));
    assert!(enabled(crate::rules::by_number(6).unwrap(), &[6]));
}
proptest::proptest! {
    #[test]
    fn selecting_a_project_rule_never_creates_a_source_visitor(number in proptest::sample::select(&[1u16,3,4][..]), other in 5..100u16){
        assert!(!enabled(crate::rules::by_number(number).unwrap(),&[number,other]));
    }
}
