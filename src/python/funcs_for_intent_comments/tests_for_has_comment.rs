use super::test_support_for_check_intent_comments::verify;

const SOURCE: &str = "x = 1  # previous result\nclass B: pass";
const EXPECTED: &[usize] = &[2];

#[test]
fn trailing_comment_belongs_to_previous_statement() {
    verify(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn stacked_comments_can_include_directives(word in "item_[a-z]{1,9}") {
        let source = format!("# {word}\n# noqa: D101\nclass D: pass");
        verify(&source, &[]);
    }
}
