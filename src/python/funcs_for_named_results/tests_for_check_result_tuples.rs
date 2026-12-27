use super::test_support_for_check_result_tuples::*;
const SOURCE: &str = "变量 = 0\r\nasync def run() -> tuple[int,str]: ...";
const NAME: &str = "run";
const LINE: usize = 2;
const ARITY: usize = 2;

#[test]
fn unicode_and_crlf() {
    verify(SOURCE, NAME, LINE, ARITY);
}
proptest::proptest! {
    #[test]
    fn annotation_line_follows_prefix(n in 0usize..10) {
        let source = format!("{}def run() -> typing.Tuple[int, str]: ...", "\r\n".repeat(n));
        verify(&source, "run", n + 1, 2);
    }
}
