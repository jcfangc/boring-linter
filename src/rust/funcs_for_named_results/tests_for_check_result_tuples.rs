use super::test_support_for_check_result_tuples::verify;
const SOURCE: &str = "fn f()->Result<u8,(u8,u8)>{todo!()}";
const EXPECTED: &[usize] = &[];
#[test]
fn only_success_channel() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn report_in_source_order(name in "api_[a-z]{1,8}") {
        let source = format!("fn {name}()->(i32,i32){{todo!()}}\nfn g()->(bool,bool){{todo!()}}");
        verify(&source, &[1, 2]);
    }
}
