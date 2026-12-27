use super::test_support_for_review_variable_annotations::verify;
const SOURCE: &str = "async def f():\n x=1";
const EXPECTED: &[usize] = &[2];
#[test]
fn async_local_is_checked() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn async_parameter_reassignment(name in "item_[a-z]{1,8}") {
        let source = format!("async def f({name}):\n {name}=1");
        verify(&source, &[]);
    }
}
