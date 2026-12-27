use super::{test_support_for_operation::*, *};
#[test]
fn unknown_companion_preserves_positive_evidence() {
    let example = Example::default();
    let mut groups = RelationSignatures::new(true, true);
    groups
        .operation(Path::new(example.sql_path))
        .unwrap()
        .observe(read(example.observed), witness(example.first_line, false));
    groups.unknown(Path::new(example.rust_path));
    assert_eq!(groups.diagnostics().count(), 1);
    // boring:reason[51] The companion must mark the original group incomplete before reporting.
}

proptest::proptest! {
    #[test]
    fn repeated_unknown_is_idempotent(count in 1usize..20) {
        let example = Example::default();
        let mut groups = RelationSignatures::new(true, true);
        for _ in 0..count {
            groups.unknown(Path::new(example.sql_path));
        }
        assert_eq!(groups.operations.len(), 1);
        assert!(groups.operation(Path::new(example.sql_path)).unwrap().incomplete);
        assert_eq!(groups.diagnostics().count(), 0);
    }
}
