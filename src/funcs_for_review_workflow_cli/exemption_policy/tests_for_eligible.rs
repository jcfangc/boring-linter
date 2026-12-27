//! A saved database exception alone cannot establish test discovery.
use super::test_support_for_exemption_policy::*;
use super::*;
use crate::rules::ExemptionScope;

const REASON: &str = "The migration test target is enabled by the workspace feature.";
const MIGRATION: u16 = 62;
const OWNER: &str = "migrations/init.sql";

#[test]
fn missing_evidence_blocks_database_approvals() {
    let entry = record(MIGRATION, ExemptionScope::File(OWNER.into()), REASON);
    assert!(!entry.eligible(None));
    assert!(!entry.eligible(Some(&rust::DatabaseTestReview::default())));
}

proptest::proptest! {
    #[test]
    fn only_database_pairs_require_wiring_evidence(number in 1u16..=97) {
        let entry = record(number, ExemptionScope::File(OWNER.into()), REASON);
        assert_eq!(entry.eligible(None), !matches!(number, 61..=63));
    }
}
