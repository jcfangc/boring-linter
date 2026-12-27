use super::test_support_for_review_variable_annotations::verify;
const SOURCE: &str = "match x:\n case 1:\n  y:int\n case _:\n  y=2";
const EXPECTED: &[usize] = &[];
#[test]
fn cases_share_bindings() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn case_body_is_checked(name in "item_[a-z]{1,8}") {
        let source = format!("match x:\n case _:\n  {name}=1");
        verify(&source, &[3]);
    }
}
