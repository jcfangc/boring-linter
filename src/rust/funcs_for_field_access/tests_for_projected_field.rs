use super::test_support_for_review_field_access::verify;
const SOURCE: &str = "fn f(){x.a.get().b;}";
const EXPECTED: &[usize] = &[];
#[test]
fn calls_break_chain() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn index_and_reference_preserve_owner(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{(&x.{name}[i]).b;}}");
        verify(&source, &[1]);
    }
}
