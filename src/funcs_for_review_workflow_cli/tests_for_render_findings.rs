//! Stale records remain independent obligations even without matching diagnostics.
use super::{Path, Severity, render_findings, test_support_for_exemption::entry};
const ROOT: &str = ".";
const RULE: u16 = 22;
#[test]
fn silent_expired_rule_is_reported_exactly_once() {
    let root = Path::new(ROOT);
    let blocked = render_findings(
        |rows, numbers| {
            // Summary deduplication must not discard the stale diagnostic.
            assert_eq!(numbers, &[RULE]);
            assert_eq!(rows.len(), 1);
            assert!(matches!(rows[0].severity, Severity::Stale(_)));
            Ok(())
        },
        Default::default(),
        root,
        Some(root),
        &[entry(RULE)],
        &[RULE],
        None,
    )
    .unwrap();
    assert!(blocked);
}
proptest::proptest! {
    #[test]
    fn an_unselected_stale_record_blocks_independently_of_the_selection(number in 50000..60000u16, selected in 1..100u16){
        let root=Path::new(ROOT);
        let result=render_findings(|rows,numbers|{
            assert_eq!(numbers,&[selected,number]);
            assert_eq!(rows.len(),1);
            Ok(())
        },Default::default(),root,Some(root),&[entry(number)],&[selected],None).unwrap();
        proptest::prop_assert!(result);
    }
}
