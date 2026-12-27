use super::test_support_for_check_intent_comments::verify;

const SOURCE: &str = "#!/usr/bin/python\n# coding: utf-8\nclass C: pass";
const EXPECTED: &[usize] = &[3];

#[test]
fn shebang_and_cookie_are_metadata() {
    verify(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn type_ignore_codes_are_metadata(word in "item_[a-z]{1,9}") {
        let source = format!("# type: ignore[{word}]\nclass C: pass");
        verify(&source, &[2]);
    }
}
