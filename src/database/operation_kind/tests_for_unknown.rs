use super::{test_support_for_operation_kinds::source, *};
#[test]
fn parse_gap_prevents_absence_claim() {
    const LINE: usize = 1;
    let reasons = Default::default();
    let site = source(None, &reasons);
    let mut groups = OperationKinds::new(true);
    groups.observe(&site, LINE, &Effect::Read);
    groups.unknown(site.path);
    assert_eq!(groups.missing_writes().count(), 0);
    // boring:reason[51] The parse gap must affect the already observed read before finalization.
}
proptest::proptest! {
    #[test]
    fn unrelated_gaps_do_not_hide_missing_writes(other in "backup_[a-z]{1,8}") {
        let mut groups = OperationKinds::new(true);
        groups.unknown(Path::new(&format!("src/databases/mutation/apples/{other}.rs")));
        groups.observe(&source(None,&Default::default()),1,&Effect::Read);
        assert_eq!(groups.missing_writes().count(),1);
    }
}
