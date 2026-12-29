use super::*;
const RULE: u16 = 74;
#[test]
fn repository_reminder_points_to_root() {
    let row = finding(RULE);
    assert_eq!(row.path, Path::new("."));
    assert_eq!(row.line, 1);
    assert_eq!(row.rule, "SHARED_CODE_RESPONSIBILITY");
    assert!(row.exemption_reason.is_none());
}
proptest::proptest! {
    #[test]
    fn guidance_matches_selected_catalog_entry(number in proptest::sample::select(vec![28u16,44,49,52,67,72,74,76,79,106,107])) {
        let row = finding(number);
        let entry = crate::rules::by_number(number).unwrap();
        assert_eq!(row.rule,entry.code);
        assert_eq!(row.cause,entry.title);
        assert_eq!(row.remedy,entry.requirements);
        assert!(matches!(row.severity,Severity::Review));
    }
}
