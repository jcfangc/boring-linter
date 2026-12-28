use super::test_support_for_scan::verify;
use crate::consts::DELETE_ERROR;
const SOURCE: &str = "shutil.rmtree(p, False)";
const EXPECTED: &[usize] = &[];
#[test]
fn arg_boundary() {
    verify(SOURCE, &DELETE_ERROR, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn arg_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("shutil.rmtree(path={name}, ignore_errors=True)");
        verify(&source, &DELETE_ERROR, &[1]);
    }
}
