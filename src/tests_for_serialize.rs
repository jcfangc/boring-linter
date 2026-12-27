//! The JSON severity field must remain a string across lock format changes.
use super::test_support_for_severity::stale;
use super::*;

#[test]
fn ordinary_statuses_keep_their_published_spelling() {
    assert_eq!(serde_json::to_value(Severity::Review).unwrap(), "review");
    assert_eq!(serde_json::to_value(Severity::Exempt).unwrap(), "exempt");
    assert_eq!(serde_json::to_value(Severity::Error).unwrap(), "error");
}

proptest::proptest! {
    #[test]
    fn evidence_never_leaks_into_the_status_field(recorded in ".{0,64}", number in 1u16..=u16::MAX) {
        assert_eq!(serde_json::to_value(stale(number, &recorded, 1)).unwrap(), "stale");
    }
}
