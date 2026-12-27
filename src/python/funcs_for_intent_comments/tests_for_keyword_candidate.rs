use super::test_support_for_check_intent_comments::verify;

const SOURCE: &str = "match = type\ntype = 1\ntype Payload = str";
const EXPECTED: &[usize] = &[3];

#[test]
fn soft_keywords_as_names_do_not_trigger() {
    verify(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn unicode_identifier_suffix_is_not_a_keyword(word in "item_[a-z]{1,9}") {
        let source = format!("classé{word} = 1\nmatch_{word} = 2");
        verify(&source, &[]);
    }
}
