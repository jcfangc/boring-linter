use super::test_support_for_check_result_tuples::verify;
const SOURCE: &str = "impl T for A{fn f()->(A,B){todo!()}}";
const EXPECTED: &[usize] = &[];
#[test]
fn skip_implementation_contract() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn inherent_method_owns_contract(name in "api_[a-z]{1,8}") {
        let source = format!("impl A{{fn {name}()->(A,B){{todo!()}}}}");
        verify(&source, &[1]);
    }
}
