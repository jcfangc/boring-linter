use super::{test_support_for_operation::*, *};
#[test]
fn empty_mutation_has_no_inferred_target() {
    let example = Example::default();
    let operation = Operation::new(OperationKind::Mutation, example.declared);
    assert!(operation.kind == OperationKind::Mutation);
    assert!(operation.diagnostic(true).is_none());
}

proptest::proptest! {
    #[test]
    fn preserves_schema_and_spelling(directory in "[A-Z][a-z]{1,8}[.][A-Za-z_]{1,9}") {
        let operation = Operation::new(OperationKind::Query, &directory);
        assert_eq!(operation.directory, directory);
        assert!(
            !operation.incomplete && operation.names.is_empty() && operation.unrepresentable.is_empty()
        );
    }
}
