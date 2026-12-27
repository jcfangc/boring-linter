//! Only stale approvals require the upper-case terminal warning.
use super::test_support_for_severity::stale;
use super::*;

#[test]
fn ordinary_statuses_are_distinct() {
    assert_eq!(Severity::Review.label(), "review");
    assert_eq!(Severity::Exempt.label(), "exempt");
    assert_eq!(Severity::Error.label(), "error");
}

proptest::proptest! {
    #[test]
    fn stale_emphasis_is_independent_of_batch_size(count in 1usize..=usize::MAX) {
        assert_eq!(stale(6, "previous", count).label(), "STALE");
    }
}
