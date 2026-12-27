use super::test_support_for_review_variable_annotations::verify;
const SOURCE: &str = "def f(x):\n x=1";
const EXPECTED: &[usize] = &[];
#[test]
fn parameter_reassignment() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn siblings_have_independent_parameters(name in "item_[a-z]{1,8}") {
        let source = format!("def f({name}):\n {name}=1\ndef g():\n {name}=2");
        verify(&source, &[4]);
    }
}
