//! Converting a legacy approval never silently refreshes a known published hash.
use super::{OldExemption, migrate, select_rule};
const REVIEWER: &str = "REVIEWER_REQUIREMENTS";
const REASON: &str = "Reviewed the previous document";
#[test]
fn missing_original_pin_yields_historical_evidence() {
    let record = migrate(OldExemption {
        rule: REVIEWER.into(),
        fingerprint: None,
        reason: REASON.into(),
    })
    .unwrap();
    let rule = select_rule(record.number).unwrap();
    assert_eq!(record.number, 1);
    assert_ne!(record.fingerprint, rule.fingerprint(&record.scope));
    assert_eq!(record.reason, REASON);
}
proptest::proptest! {
    #[test]
    fn preserve_unrecognized_historical_digests(digest in "f[0-9a-f]{63}"){
        let record=OldExemption{rule:REVIEWER.into(),fingerprint:Some(digest.clone()),reason:REASON.into()};
        proptest::prop_assert_eq!(migrate(record).unwrap().fingerprint,digest);
    }
}
