use super::test_support_for_review_variable_annotations::verify;
const SOURCE: &str = "def f(x):\n def g():\n  nonlocal x\n  x=2";
const EXPECTED: &[usize] = &[];
#[test]
fn closure_rebinds_outer() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn nonlocal_does_not_escape_closure(name in "item_[a-z]{1,8}") {
        let source = format!("def f({name}):\n def g():\n  nonlocal {name}\n  {name}=1\n{name}=2");
        verify(&source, &[5]);
    }
}
