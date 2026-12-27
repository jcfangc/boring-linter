use super::{test_support_for_operation_kinds::source, *};
#[test]
fn a_reason_covers_only_the_selected_read() {
    const SQL: &str = "-- boring:reason[70] Check the compatibility receipt.\nSELECT 1;\nSELECT 2;";
    const COMMENT: usize = 1;
    const EXPLAINED: usize = 2;
    const PENDING: usize = 3;
    let reasons = boring_linter::general::LineReasons::new(SQL, std::iter::once(COMMENT));
    let site = source(None, &reasons);
    let mut groups = OperationKinds::new(true);
    groups.observe(&site, EXPLAINED, &Effect::Read);
    groups.observe(&site, PENDING, &Effect::Read);
    assert_eq!(groups.missing_writes().next().unwrap().line, PENDING);
    // boring:reason[51] Both statement reasons must be resolved against a single operation before reporting.
}
proptest::proptest! {
    #[test]
    fn rust_call_position_overrides_sql_offset(line in 2usize..1000) {
        let mut groups = OperationKinds::new(true);
        groups.observe(&source(Some(line),&Default::default()),1,&Effect::Read);
        assert_eq!(groups.missing_writes().next().unwrap().line,line);
    }
}
