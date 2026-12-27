use super::test_support_for_check_result_tuples::verify;
const SOURCE: &str = "trait T{fn f()->(A,B);}";
const EXPECTED: &[usize] = &[1];
#[test]
fn contract_without_body() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn default_method_owns_contract(name in "api_[a-z]{1,8}") {
        let source = format!("trait T{{fn {name}()->(A,B){{todo!()}}}}");
        verify(&source, &[1]);
    }
}
