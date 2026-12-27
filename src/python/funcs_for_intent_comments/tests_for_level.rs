use super::test_support_for_check_intent_comments::verify;

const SOURCE: &str = "def run():\n\tif active:\n\t\t# record result\n\t\treturn 1";
const EXPECTED: &[usize] = &[];

#[test]
fn tab_indented_comment_matches_suite() {
    verify(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn outer_indent_does_not_explain_inner_statement(word in "item_[a-z]{1,9}") {
        let source = format!("def run():\n    if active:\n    # {word}\n        return 1");
        verify(&source, &[4]);
    }
}
