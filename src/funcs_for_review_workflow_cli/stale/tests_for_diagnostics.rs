//! Distinct approvals for one rule count as one affected rule.
use super::test_support_for_stale::historical;
use super::*;

#[test]
fn empty_lock_has_no_stale_entries() {
    assert!(diagnostics(&[]).is_empty());
}

proptest::proptest! {
    #[test]
    fn counts_match_independent_groups(numbers in proptest::collection::vec(1u16..8, 1..18)) {
        let entries: Vec<_> = numbers.iter().map(|n| historical(*n, &BTreeMap::default())).collect();
        let records: Vec<_> = entries.iter().collect();
        let results = diagnostics(&records);
        let mut unique = numbers.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(results.len(), numbers.len());
        for (result, expected) in results.iter().zip(numbers) {
            let Severity::Stale(info) = &result.severity else {panic!("expected stale lock")};
            assert_eq!(info.affected_rules, unique.len());
            assert_eq!(info.stale_entries, results.len());
            assert_eq!(info.number, expected);
        }
    }
}
