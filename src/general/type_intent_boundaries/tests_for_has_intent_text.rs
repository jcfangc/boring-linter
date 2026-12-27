use super::has_intent_text;
#[test]
fn meaningful_text_can_follow_marker() {
    assert!(has_intent_text("TODO 保留顺序"));
    assert!(!has_intent_text("FixMe... tBd"));
}
proptest::proptest! {
    #[test]
    fn punctuation_never_credits_placeholder(padding in "[!?., ]{0,12}") {
        assert!(!has_intent_text(&format!("{padding}XXX{padding}")));
    }
}
