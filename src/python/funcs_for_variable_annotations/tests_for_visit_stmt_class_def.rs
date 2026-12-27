use super::test_support_for_review_variable_annotations::verify;
const SOURCE: &str = "x:int\nclass A:\n x=1";
const EXPECTED: &[usize] = &[3];
#[test]
fn class_body_has_own_bindings() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn class_variable_is_not_method_local(name in "item_[a-z]{1,8}") {
        let source = format!("class A:\n {name}:int\n def f(self):\n  {name}=2");
        verify(&source, &[4]);
    }
}
