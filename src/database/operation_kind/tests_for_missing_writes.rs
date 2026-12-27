use super::{test_support_for_operation_kinds::source, *};
#[test]
fn transaction_control_is_not_a_read() {
    const LINE: usize = 1;
    let mut groups = OperationKinds::new(true);
    groups.observe(&source(None, &Default::default()), LINE, &Effect::Neutral);
    assert_eq!(groups.missing_writes().count(), 0);
    // boring:reason[51] Finalization consumes the registry populated by the neutral statement.
}
proptest::proptest! {
    #[test]
    fn companion_write_satisfies_any_number_of_reads(count in 1usize..32) {
        let mut groups = OperationKinds::new(true);
        for line in 1..=count {
            groups.observe(&source(None,&Default::default()),line,&Effect::Read);
        }
        groups.observe(&source(Some(4),&Default::default()),1,&Effect::Write("UPDATE"));
        assert_eq!(groups.missing_writes().count(),0);
    }
}
