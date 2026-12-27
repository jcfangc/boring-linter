use super::test_support_for_review_variable_annotations::verify;
const SOURCE: &str = "x:int\nx=1";
const EXPECTED: &[usize] = &[];
#[test]
fn forward_declaration_is_enough() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn member_type_is_not_local(name in "item_[a-z]{1,8}") {
        let source = format!("obj.{name}:int\n{name}=1");
        verify(&source, &[2]);
    }
}
