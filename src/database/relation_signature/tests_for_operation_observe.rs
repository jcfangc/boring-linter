use super::{test_support_for_operation::*, *};
#[test]
fn later_explanations_cannot_hide_an_earlier_use() {
    let example = Example::default();
    let mut operation = Operation::new(OperationKind::Query, example.declared);
    operation.observe(read(example.observed), witness(example.first_line, false));
    operation.observe(read(example.observed), witness(example.second_line, true));
    assert!(!operation.names[example.observed].explained);
    // boring:reason[51] The second observation must update the original record before inspection.
}

proptest::proptest! {
    #[test]
    fn earliest_outstanding_use_wins(a in 1usize..1000, b in 1usize..1000, c in 1usize..1000) {
        let example = Example::default();
        let mut operation = Operation::new(OperationKind::Query, example.declared);
        operation.observe(read(example.observed), witness(a, false));
        operation.observe(read(example.observed), witness(b, true));
        operation.observe(read(example.observed), witness(c, false));
        assert_eq!(operation.names[example.observed].line, a.min(c));
        assert!(!operation.names[example.observed].explained);
    }
}
