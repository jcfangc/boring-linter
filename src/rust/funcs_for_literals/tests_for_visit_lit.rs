use super::test_support_for_review_literals::verify;
const SOURCE: &str = "fn f(){true;false;}";
const EXPECTED: &[usize] = &[];
#[test]
fn boolean_is_outside_policy() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn byte_and_c_strings_are_literals(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{b\"{name}\";\nc\"{name}\";}}");
        verify(&source, &[1, 2]);
    }
}
