use super::test_support_for_review_variable_annotations::verify;
const SOURCE: &str = "def f():\n global x\n x=2";
const EXPECTED: &[usize] = &[];
#[test]
fn global_rebinds_outer() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn global_names_do_not_bind_other_locals(name in "item_[a-z]{1,8}") {
        let source = format!("def f():\n global x,{name}\n {name}=1\n y=2");
        verify(&source, &[4]);
    }
}
