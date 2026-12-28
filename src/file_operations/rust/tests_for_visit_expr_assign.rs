use super::test_support_for_scan::verify;
use crate::consts::DELETE_ERROR;
const SOURCE: &str = "fn run(){_=fs::remove_dir(p);}";
const EXPECTED: &[usize] = &[1];
#[test]
fn visit_expr_assign_boundary() {
    verify(SOURCE, &DELETE_ERROR, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_expr_assign_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{_=fs::remove_file({name});}}");
        verify(&source, &DELETE_ERROR, &[1]);
    }
}
