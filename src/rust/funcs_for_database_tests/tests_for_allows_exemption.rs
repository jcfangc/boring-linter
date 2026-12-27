//! Eligibility does not extend to adjacent rules, sibling files or directories.
use super::DatabaseTestReview;
use std::path::Path;
const RULE: u16 = 61;
const SOURCE: &str = "src/find.rs";
#[test]
fn no_evidence_denies_a_lock() {
    assert!(!DatabaseTestReview::default().allows_exemption(RULE, Path::new(SOURCE)));
}
proptest::proptest! {
    #[test]
    fn both_number_and_path_must_match(a in 61u16..=63,b in 61u16..=63,first in 0..4u8,second in 0..4u8) {
        let file=format!("src/{first}.rs");
        let other=format!("src/{second}.rs");
        let review=DatabaseTestReview { unverified:[(a,[file.into()].into())].into(),..Default::default() };
        assert_eq!(review.allows_exemption(b,Path::new(&other)),a==b && first==second);
        assert!(!review.allows_exemption(a,Path::new("src")));
    }
}
