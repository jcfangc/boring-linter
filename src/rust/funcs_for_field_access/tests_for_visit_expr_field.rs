use super::test_support_for_review_field_access::verify;
const SOURCE: &str = "fn f(){a.b\n.c\n.d=next();}";
const EXPECTED: &[usize] = &[2];
#[test]
fn chain_has_one_crossing() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn receiver_and_argument_are_independent(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{x.{name}.b.call(\ny.a.b);}}");
        verify(&source, &[1, 2]);
    }
}
