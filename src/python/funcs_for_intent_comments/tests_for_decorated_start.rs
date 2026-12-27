use super::test_support_for_check_intent_comments::verify;

const SOURCE: &str = "@outer\n# explain inner\n@inner\nclass T: pass";
const EXPECTED: &[usize] = &[4];

#[test]
fn only_first_decorator_can_receive_intent() {
    verify(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn multiline_decorator_keeps_prefix(word in "item_[a-z]{1,9}") {
        let source = format!("# register {word}\n@(\n    dispatch.{word}\n)\n@wrap\nclass T: pass");
        verify(&source, &[]);
    }
}
