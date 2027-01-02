//! Repository reminders and file decisions have distinct coverage.
use super::super::{ExemptionScope, test_support_for_exemption::entry};
const RULE: u16 = 6;
const REMINDER: u16 = 1;
const FILE: &str = "src/lib.rs";
#[test]
fn reminders_do_not_move_to_source_files() {
    assert!(!entry(REMINDER).covers(Some(&ExemptionScope::File(FILE.into()))));
}
proptest::proptest! {
 #[test]
 fn directories_respect_components(name in "[a-z]{1,12}"){
  let mut row=entry(RULE);
  row.scope=ExemptionScope::Directory(name.clone().into());
  let sibling=ExemptionScope::File(format!("{name}_other/a.rs").into());
  let child=ExemptionScope::File(format!("{name}/a.rs").into());
  proptest::prop_assert!(!row.covers(Some(&sibling)));
  proptest::prop_assert!(row.covers(Some(&child)));
 }
}
