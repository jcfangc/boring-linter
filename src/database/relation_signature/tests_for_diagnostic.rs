use super::{test_support_for_operation::*, *};
const COMBINED: &str = "apples__orders";
#[test]
fn incomplete_scan_cannot_reject_extra_names() {
    let example = Example::default();
    let mut operation = Operation::new(OperationKind::Query, COMBINED);
    operation.observe(read(example.declared), witness(example.first_line, false));
    assert!(operation.diagnostic(true).is_some());
    operation.incomplete = true;
    assert!(operation.diagnostic(true).is_none());
    // boring:reason[51] The same operation must switch to incomplete after its exact comparison.
}

proptest::proptest! {
    #[test]
    fn canonical_pair_is_order_independent(a in "a[a-z]{1,6}", b in "b[a-z]{1,6}") {
        let example = Example::default();
        let directory = format!("{a}__{b}");
        let mut operation = Operation::new(OperationKind::Query, &directory);
        operation.observe(read(&b), witness(example.first_line, false));
        assert!(operation.diagnostic(false).is_none());
        operation.observe(read(&a), witness(example.second_line, false));
        assert!(operation.diagnostic(true).is_none());
    }
}
