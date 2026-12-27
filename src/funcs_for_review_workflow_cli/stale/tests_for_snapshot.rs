//! Stored evidence must reproduce the static catalog digest in sorted key order.
use super::test_support_for_stale::historical;
use super::*;
use crate::rules::ExemptionScope;

#[test]
fn retired_rule_has_no_snapshot() {
    assert!(snapshot(2).is_empty());
}

proptest::proptest! {
    #[test]
    fn snapshots_reproduce_the_build_digest(index in 0..RULES.len()) {
        let rule = &RULES[index];
        let evidence = snapshot(rule.number);
        let old = historical(rule.number, &evidence);
        assert_eq!(old.fingerprint, rule.fingerprint(&ExemptionScope::Repository));
        assert!(inputs(rule.number).windows(2).all(|pair|pair[0].name < pair[1].name));
    }
}
