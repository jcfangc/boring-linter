use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "open(p,\"r\")";
const EXPECTED: &[usize] = &[];
#[test]
fn visit_expr_call_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_expr_call_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("process(open({name},\"wb\"))");
        verify(&source, &OVERWRITE, &[1]);
    }
}
