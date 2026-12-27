use super::test_support_for_review_variable_annotations::verify;
const SOURCE: &str = "a,b=pair\nc=d=1";
const EXPECTED: &[usize] = &[];
#[test]
fn skip_unpack_and_chain() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn attribute_does_not_declare_local(name in "item_[a-z]{1,8}") {
        let source = format!("obj.{name}=1\n{name}=2");
        verify(&source, &[2]);
    }
}
