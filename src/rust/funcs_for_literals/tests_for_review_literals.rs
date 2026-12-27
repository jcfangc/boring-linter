use super::test_support_for_review_literals::verify;
const SOURCE: &str = "fn f(x:i32){match x {\n42 => \"answer\",\n_ => \"unknown\"}}";
const EXPECTED: &[usize] = &[2, 2, 3];
#[test]
fn patterns_and_expressions() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn raw_text_uses_start_line(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{\nr#\"{name}\ncontinued\"#;}}");
        verify(&source, &[2]);
    }
}
