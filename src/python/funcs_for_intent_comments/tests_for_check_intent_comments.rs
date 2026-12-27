use super::test_support_for_check_intent_comments::verify;

const SOURCE: &str = "\u{feff}# first\r\nclass A: pass\rclass B: pass";
const EXPECTED: &[usize] = &[3];

#[test]
fn normalizes_bom_and_line_endings() {
    verify(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn string_contents_never_document_a_class(word in "item_[a-z]{1,9}") {
        let source = format!("text = \"# {word}\"\nclass Target: pass");
        verify(&source, &[2]);
    }
}
