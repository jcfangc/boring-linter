//! Unsupported entries can only be removed. Supported ones require an explicit new pin.
use super::test_support_for_stale::historical;
use super::*;
const RETIRED: u16 = 2;
const SINGLE: usize = 1;

#[test]
fn retired_rule_never_offers_a_replacement_pin() {
    // boring:reason[24] An empty input map represents the historical lock format with no recorded dependencies.
    let old = historical(RETIRED, &BTreeMap::default());
    let result = diagnostic(&old, SINGLE, SINGLE);
    assert!(result.remedy.contains("Remove"));
    assert!(matches!(result.severity, Severity::Stale(info) if info.current.is_none()));
}

proptest::proptest! {
    #[test]
    fn unverified_lock_still_shows_the_current_pin(count in 1usize..1000) {
        let old = historical(6, &BTreeMap::default());
        let result = diagnostic(&old, count, SINGLE);
        let Severity::Stale(info) = result.severity else {panic!("expected stale lock")};
        assert_eq!(info.current, Some(by_number(6).unwrap().fingerprint(&old.scope)));
        assert_eq!(info.changed_inputs, None);
        assert_eq!(info.stale_entries, count);
    }
}
