use super::test_support_for_review_literals::verify;
const SOURCE: &str = "const _:i32=42;";
const EXPECTED: &[usize] = &[1];
#[test]
fn anonymous_constant_is_reviewed() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn only_named_constants_are_skipped(name in "item_[a-z]{1,8}") {
        let source = format!("const {name}:&str=\"{name}\";\nconst _:&str=\"{name}\";");
        verify(&source, &[2]);
    }
}
