use super::*;
#[test]
fn reasons_need_text_after_the_rule_number() {
    assert!(!explains_decision("// boring:reason[25] TODO", "", 1));
    assert!(explains_decision(
        "# boring:reason[25] Keep only positive totals.",
        "",
        1
    ));
}
proptest::proptest! {
    #[test]
    fn inner_docs_never_pay_for_a_decision(text in "[a-z]{1,12}") {
        assert!(!explains_decision(&format!("//! {text}"),"",1));
    }
}
