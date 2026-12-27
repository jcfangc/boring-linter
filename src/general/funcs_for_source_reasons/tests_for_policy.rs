//! Keep each syntax family bound to its public selector.
use super::*;
#[test]
fn rule_identity_is_explicit() {
    assert_eq!(policy("MATERIALIZATION_REVIEW").unwrap().number, 24);
    assert_eq!(policy("LOOP_BRANCH_REVIEW").unwrap().number, 25);
    assert_eq!(policy("ANONYMOUS_TUPLE").unwrap().number, 26);
    assert_eq!(policy("RUST_BORROW_PARAMETER").unwrap().number, 50);
}
proptest::proptest! {
    #[test]
    fn no_fallback_for_unknown_rules(suffix in "[A-Z]{1,20}"){
        assert!(policy(&format!("ANONYMOUS_TUPLE_{suffix}")).is_none());
    }
}
