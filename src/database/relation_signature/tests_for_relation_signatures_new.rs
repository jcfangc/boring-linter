use super::{test_support_for_operation::*, *};
#[test]
fn disabled_scan_never_allocates_groups() {
    let example = Example::default();
    let mut groups = RelationSignatures::new(false, true);
    groups.unknown(Path::new(example.sql_path));
    assert!(groups.operations.is_empty());
    // boring:reason[51] The disabled registry must survive the unknown input for inspection.
}

proptest::proptest! {
    #[test]
    fn selection_and_completeness_are_independent(active in proptest::bool::ANY, full in proptest::bool::ANY) {
        let example = Example::default();
        let mut groups = RelationSignatures::new(active, full);
        assert_eq!(groups.operation(Path::new(example.sql_path)).is_some(), active);
        assert_eq!(groups.full_scope, full);
    }
}
