use super::test_support_for_check_result_tuples::verify;
const SOURCE: &str = "fn f()->((Result<((A,B)),E>)){todo!()}";
const EXPECTED: &[usize] = &[1];
#[test]
fn parenthesized_result_and_payload() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn nested_group_around_type(name in "api_[a-z]{1,8}") {
        let source = format!("fn {name}()->((((A,B)))){{todo!()}}");
        verify(&source, &[1]);
    }
}
