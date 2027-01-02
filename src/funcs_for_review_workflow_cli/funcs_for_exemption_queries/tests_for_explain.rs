//! An inherited decision cannot supply a renewal pin for a narrower scope.
use super::super::test_support_for_exemption::entry;
use super::{ExemptionScope, explain, select_rule};
const RULE: u16 = 6;
#[test]
fn exact_stale_records_are_not_active() {
    let row = entry(RULE);
    let info = explain(
        select_rule(RULE).unwrap(),
        &row.scope,
        std::slice::from_ref(&row),
        None,
    );
    assert!(info.stale.is_some());
    assert!(info.effective.is_none());
}
proptest::proptest! {
 #[test]
 fn inherited_pins_remain_distinct(name in "[a-z]{1,12}"){
  let rule=select_rule(RULE).unwrap();
  let mut row=entry(RULE);
  row.fingerprint=rule.fingerprint(&row.scope);
  let target=ExemptionScope::File(format!("{name}.rs").into());
  let info=explain(rule,&target,std::slice::from_ref(&row),None);
  proptest::prop_assert_eq!(info.effective.unwrap().scope,&row.scope);
  proptest::prop_assert_eq!(info.fingerprint,Some(rule.fingerprint(&target)));
 }
}
