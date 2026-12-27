use super::test_support_for_check_result_tuples::verify;
const SOURCE: &str = "fn f()->::std::result::Result<(A,B),E>{todo!()}\nfn g()->core::result::Result<(A,B),E>{todo!()}";
const EXPECTED: &[usize] = &[1, 2];
#[test]
fn qualified_success() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn reject_lookalike_prefix(name in "api_[a-z]{1,8}") {
        let source = format!("fn f()->{name}::std::result::Result<(A,B),E>{{todo!()}}");
        verify(&source, &[]);
    }
}
