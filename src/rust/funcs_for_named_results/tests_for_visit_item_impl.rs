use super::test_support_for_check_result_tuples::verify;
const SOURCE: &str = "impl T for A{fn f(){impl B{fn g()->(A,B){todo!()}}}\nfn h()->(A,B){todo!()}}";
const EXPECTED: &[usize] = &[1];
#[test]
fn restore_outer_trait_context() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn inherent_impl_after_trait_impl(name in "api_[a-z]{1,8}") {
        let source = format!("impl T for A{{fn {name}()->(A,B){{todo!()}}}}\nimpl B{{fn {name}()->(A,B){{todo!()}}}}");
        verify(&source, &[2]);
    }
}
