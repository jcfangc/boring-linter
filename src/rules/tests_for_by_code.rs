//! Internal diagnostic codes must resolve to the rule that emitted them.
use super::*;

#[test]
fn partial_codes_do_not_select_a_rule() {
    assert!(by_code("REVIEWER").is_none());
    assert!(by_code("reviewer_requirements").is_none());
    assert_eq!(by_code("REVIEWER_REQUIREMENTS").unwrap().number, 1);
}

proptest::proptest! {
    #[test]
    fn catalog_codes_round_trip(index in 0..RULES.len(), suffix in "[a-z]{1,12}") {
        let rule = &RULES[index];
        assert_eq!(by_code(rule.code).unwrap().number, rule.number);
        assert!(by_code(&format!("{}{suffix}", rule.code)).is_none());
    }
}
