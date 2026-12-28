use super::test_support_for_scan::verify;
use crate::consts::WRITE_ERROR;
const SOURCE: &str = "fn run(){fixture.write(path,content);}";
const EXPECTED: &[usize] = &[];
#[test]
fn visit_expr_method_call_boundary() {
    verify(SOURCE, &WRITE_ERROR, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_expr_method_call_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{{name}.sync_data().ok();}}");
        verify(&source, &WRITE_ERROR, &[1]);
    }
}
