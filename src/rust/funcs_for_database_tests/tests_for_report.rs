//! Exemption eligibility follows the structured verdict even if diagnostic text overlaps.
use super::{DatabaseTestReview, TestProblem};
use std::path::Path;
const RULE: u16 = 61;
const OWNER: &str = "find.rs";
const TEST: &str = "tests_for_find.rs";
const MESSAGE: &str = "Cannot verify conditional test wiring for";

#[test]
fn required_failure_cannot_grant_confirmation_by_message_text() {
    let mut review = DatabaseTestReview::default();
    review.report(
        RULE,
        Path::new(OWNER),
        Path::new(TEST),
        &TestProblem::Required(MESSAGE),
    );
    assert!(!review.allows_exemption(RULE, Path::new(OWNER)));
    assert!(review.findings[0].cause.contains(TEST));
    // boring:reason[51] The report mutates both the visible findings and eligibility observed together here.
}

proptest::proptest! {
    #[test]
    fn only_conditional_wiring_indexes_the_owner(rule in 61u16..=63, conditional in proptest::bool::ANY) {
        let mut review=DatabaseTestReview::default();
        let verdict=if conditional { TestProblem::UnverifiedWiring } else { TestProblem::Required(MESSAGE) };
        review.report(rule,Path::new(OWNER),Path::new(TEST),&verdict);
        assert_eq!(review.findings.len(),1);
        assert_eq!(review.findings[0].path,Path::new(OWNER));
        assert_eq!(review.allows_exemption(rule,Path::new(OWNER)),conditional);
        assert!(!review.allows_exemption(rule,Path::new(TEST)));
    }
}
