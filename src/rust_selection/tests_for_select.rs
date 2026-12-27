//! Verify default project checks and explicit selection independently.
use super::select;

#[test]
fn file_filters_defer_implicit_test_coverage() {
    let selected = select(&[], true, true);
    assert!(selected.check_roles && selected.check_ownership);
    assert_eq!(selected.shared_rules, [46, 47, 48]);
    assert!(selected.function_tests.is_empty());
    assert_eq!(select(&[], true, false).function_tests, [94, 95]);
}

proptest::proptest! {
    #[test]
    fn explicit_rules_are_unique_and_independent_of_discovery(
        ids in proptest::collection::vec(1u16..=100, 1..64),
        project in proptest::bool::ANY, restricted in proptest::bool::ANY
    ) {
        let selected = select(&ids, project, restricted);
        assert_eq!(selected.check_roles, ids.contains(&45));
        assert_eq!(selected.check_ownership, ids.contains(&27));
        let expected = ids.iter().copied().collect::<std::collections::BTreeSet<_>>();
        assert!(selected.shared_rules.iter().eq(expected.range(46..=48)));
        assert!(selected.function_tests.iter().eq(expected.range(94..=95)));
    }
}
