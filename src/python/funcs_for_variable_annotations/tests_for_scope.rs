use super::test_support_for_review_variable_annotations::verify;
const SOURCE: &str = "x:int\ndef f():\n x=1\nx=2";
const EXPECTED: &[usize] = &[3];
#[test]
fn outer_type_does_not_cover_inner() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn inner_type_does_not_leak(name in "item_[a-z]{1,8}") {
        let source = format!("def f():\n {name}:int\n{name}=2");
        verify(&source, &[3]);
    }
}
