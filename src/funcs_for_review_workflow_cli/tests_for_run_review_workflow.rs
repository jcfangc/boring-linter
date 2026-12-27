//! Repository reminders cannot grant a source rule a broader scope.
use super::{Format, ReviewWorkflowArgs, run_review_workflow};
const SOURCE: u16 = 22;
#[test]
fn source_rule_is_rejected_before_worktree_discovery() {
    let args = ReviewWorkflowArgs {
        rule: Some(SOURCE),
        exempt: None,
        reason: None,
        fingerprint: None,
        format: Format::Human,
    };
    assert!(run_review_workflow(&args).is_err());
}
proptest::proptest! {
    #[test]
    fn retired_numbers_are_rejected_in_both_output_modes(number in 50000..65000u16,json in proptest::bool::ANY){
        let format=if json{Format::Json}else{Format::Human};
        let args=ReviewWorkflowArgs{rule:Some(number),exempt:None,reason:None,fingerprint:None,format};
        let error=run_review_workflow(&args).unwrap_err();
        proptest::prop_assert!(error.to_string().contains(&number.to_string()));
    }
}
