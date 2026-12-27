//! A valid local scope cannot stand in for a global decision.
use super::{ExemptionScope, repository_exempt, select_rule, test_support_for_exemption::entry};
const SOURCE: u16 = 22;
const LOCK: &str = "boring.lock";
#[test]
fn no_record_means_no_approval() {
    let root = tempfile::tempdir().unwrap();
    assert!(!repository_exempt(root.path(), select_rule(SOURCE).unwrap()).unwrap());
}
proptest::proptest! {
    #[test]
    fn require_both_current_pin_and_repository_scope(local in proptest::bool::ANY,current in proptest::bool::ANY,name in "[a-z]{1,10}"){
        let root=tempfile::tempdir().unwrap();
        let rule=select_rule(SOURCE).unwrap();
        let mut row=entry(SOURCE);
        if local {row.scope=ExemptionScope::File(name.into());}
        if current {row.fingerprint=rule.fingerprint(&row.scope);}
        std::fs::write(root.path().join(LOCK),serde_json::to_vec(&[row]).unwrap()).unwrap();
        proptest::prop_assert_eq!(repository_exempt(root.path(),rule).unwrap(),current && !local);
    }
}
