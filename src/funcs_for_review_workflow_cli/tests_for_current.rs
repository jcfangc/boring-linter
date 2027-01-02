//! Only a pin computed at the recorded boundary is active.
use super::{ExemptionScope, select_rule, test_support_for_exemption::entry};
const EXAMPLE: u16 = 6;
#[test]
fn a_placeholder_digest_is_stale() {
    assert!(!entry(EXAMPLE).current());
}
proptest::proptest! {
 #[test]
 fn moving_a_pin_invalidates_it(name in "[a-z]{1,12}"){
  let mut record=entry(EXAMPLE);
  record.fingerprint=select_rule(EXAMPLE).unwrap().fingerprint(&record.scope);
  proptest::prop_assert!(record.current());
  record.scope=ExemptionScope::File(name.into());
  proptest::prop_assert!(!record.current());
 }
}
