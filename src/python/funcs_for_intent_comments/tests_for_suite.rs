use super::test_support_for_check_intent_comments::verify;

const SOURCE: &str = "def run():\n    first()\n\n    second()";
const EXPECTED: &[usize] = &[4];

#[test]
fn blank_line_starts_new_logic() {
    verify(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn multiline_literals_do_not_split_statements(word in "item_[a-z]{1,9}") {
        let source = format!("def run():\n    text = \"\"\"{word}\n\n{word}\"\"\"\n    return text");
        verify(&source, &[]);
    }
}
