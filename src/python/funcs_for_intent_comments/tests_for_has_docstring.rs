use super::test_support_for_check_intent_comments::verify;

const SOURCE: &str = "class T:\n    x = 1\n    \"late documentation\"";
const EXPECTED: &[usize] = &[1];

#[test]
fn late_string_cannot_document_a_class() {
    verify(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn documentation_inside_decorated_class_counts(word in "item_[a-z]{1,9}") {
        let source = format!("@wrap\nclass T:\n    \"\"\"Purpose {word}\"\"\"");
        verify(&source, &[]);
    }
}
