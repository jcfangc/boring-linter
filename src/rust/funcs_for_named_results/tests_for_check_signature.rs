use super::test_support_for_check_result_tuples::verify;
const SOURCE: &str = "fn f()->Result<\n(u8,u8),E>{todo!()}";
const EXPECTED: &[usize] = &[2];
#[test]
fn payload_line() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn singleton_is_not_multiple(name in "api_[a-z]{1,8}") {
        let source = format!("fn {name}()->(u8,){{todo!()}}");
        verify(&source, &[]);
    }
}
