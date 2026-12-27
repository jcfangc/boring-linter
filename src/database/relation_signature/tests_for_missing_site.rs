use super::{test_support_for_operation::*, *};
#[test]
fn matching_table_cannot_anchor_a_missing_table() {
    let example = Example::default();
    let mut operation = Operation::new(OperationKind::Query, example.declared);
    operation.observe(read(example.declared), witness(example.first_line, false));
    operation.observe(read(example.observed), witness(example.second_line, false));
    assert_eq!(
        operation.missing_site(&[example.observed]).unwrap().line,
        example.second_line
    );
    // boring:reason[51] Both observations must coexist for the witness lookup.
}

proptest::proptest! {
    #[test]
    fn unexplained_missing_name_has_priority(line in 2usize..10000) {
        let example = Example::default();
        let mut operation = Operation::new(OperationKind::Mutation, "inventory");
        operation.observe(read(example.declared), witness(example.first_line, true));
        operation.observe(read(example.observed), witness(line, false));
        assert_eq!(operation.missing_site(&[example.observed, example.declared]).unwrap().line, line);
    }
}
