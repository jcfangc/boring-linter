use super::{test_support_for_operation_kinds::source, *};
#[test]
fn partial_scan_has_no_absence_checks() {
    assert!(
        OperationKinds::new(false)
            .mutation(Path::new("src/databases/mutation/apples/save.sql"))
            .is_none()
    );
}
proptest::proptest! {
    #[test]
    fn only_full_scope_tracks_reads(full in proptest::bool::ANY, line in 1usize..1000) {
        let mut groups = OperationKinds::new(full);
        groups.observe(&source(None,&Default::default()),line,&Effect::Read);
        assert_eq!(groups.missing_writes().count(),usize::from(full));
    }
}
