use super::test_support_for_scan::verify;
use crate::consts::DELETE_ERROR;
const SOURCE: &str = "with contextlib.suppress(ValueError): p.unlink()";
const EXPECTED: &[usize] = &[];
#[test]
fn visit_stmt_with_boundary() {
    verify(SOURCE, &DELETE_ERROR, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_stmt_with_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("from contextlib import suppress\nwith suppress(OSError): {name}.unlink()");
        verify(&source, &DELETE_ERROR, &[2]);
    }
}
