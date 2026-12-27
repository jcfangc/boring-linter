use super::*;
#[test]
fn incomplete_reason_has_no_body() {
    assert_eq!(explanation("boring:reason[25"), "");
    assert_eq!(explanation("boring:reason[25]"), "");
}
proptest::proptest! {
    #[test]
    fn preserves_text_after_the_first_closing_bracket(number in 1u16..999, text in "[a-z]{1,20}") {
        let body = format!("boring:reason[{number}] keep [{text}]");
        assert_eq!(explanation(&body),format!(" keep [{text}]"));
    }
}
