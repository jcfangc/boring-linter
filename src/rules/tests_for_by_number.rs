//! The public number lookup cannot depend on dense or consecutive IDs.
use super::*;

#[test]
fn retired_numbers_remain_unassigned() {
    assert!(by_number(2).is_none());
    assert_eq!(by_number(3).unwrap().code, "COMMIT_REVIEW_REQUIREMENTS");
}

proptest::proptest! {
    #[test]
    fn numbers_have_at_most_one_owner(number in 0u16..=200) {
        let matches = RULES.iter().filter(|rule| rule.number == number).count();
        assert_eq!(matches, usize::from(by_number(number).is_some()));
        assert!(by_number(number).is_none_or(|rule| rule.number == number));
    }
}
