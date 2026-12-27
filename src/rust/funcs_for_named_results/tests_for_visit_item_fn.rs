use super::test_support_for_check_result_tuples::verify;
const SOURCE: &str = "fn f(){\nfn g()->(A,B){todo!()}}";
const EXPECTED: &[usize] = &[2];
#[test]
fn nested_functions_keep_own_signature() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn local_function_inside_trait_impl(name in "api_[a-z]{1,8}") {
        let source = format!("impl T for A{{fn f(){{fn {name}()->(A,B){{todo!()}}}}}}");
        verify(&source, &[1]);
    }
}
