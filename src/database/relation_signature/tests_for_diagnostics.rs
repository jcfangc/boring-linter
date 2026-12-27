use super::{test_support_for_operation::*, *};
#[test]
fn explained_mismatch_is_silent() {
    let example = Example::default();
    let mut groups = RelationSignatures::new(true, true);
    groups
        .operation(Path::new(example.sql_path))
        .unwrap()
        .observe(read(example.observed), witness(example.first_line, true));
    assert_eq!(groups.diagnostics().count(), 0);
    // boring:reason[51] The group accepts the reason before diagnostics consumes it.
}

proptest::proptest! {
    #[test]
    fn duplicates_report_once_per_operation(count in 1usize..32, full in proptest::bool::ANY) {
        let example = Example::default();
        let mut groups = RelationSignatures::new(true, full);
        let operation = groups.operation(Path::new(example.sql_path)).unwrap();
        for line in 1..=count {
            operation.observe(read(example.observed), witness(line, false));
        }
        assert_eq!(groups.diagnostics().count(), 1);
    }
}
