use super::test_support_for_scan::verify;
use crate::consts::DELETE_ERROR;
const SOURCE: &str = "fn run(){fs::remove_file(p)?;}";
const EXPECTED: &[usize] = &[];
#[test]
fn visit_stmt_boundary() {
    verify(SOURCE, &DELETE_ERROR, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_stmt_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{fs::remove_file({name});}}");
        verify(&source, &DELETE_ERROR, &[1]);
    }
}
