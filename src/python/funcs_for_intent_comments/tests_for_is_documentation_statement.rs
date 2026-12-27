use super::test_support_for_check_intent_comments::verify;

const SOURCE: &str = "class A:\n    \"TODO\"\nclass B:\n    b\"explanation\"";
const EXPECTED: &[usize] = &[1, 3];

#[test]
fn placeholder_and_bytes_are_not_docs() {
    verify(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn formatted_strings_are_not_constant_docstrings(word in "item_[a-z]{1,9}") {
        let source = format!("class T:\n    f\"about {word}\"");
        verify(&source, &[1]);
    }
}
