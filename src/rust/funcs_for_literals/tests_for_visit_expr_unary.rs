use super::test_support_for_review_literals::verify;
const SOURCE: &str = "fn f(){-\n2.5;}";
const EXPECTED: &[usize] = &[1];
#[test]
fn negative_literal_reported_once() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn negation_of_call_visits_argument(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{-{name} (\n42);}}");
        verify(&source, &[2]);
    }
}
