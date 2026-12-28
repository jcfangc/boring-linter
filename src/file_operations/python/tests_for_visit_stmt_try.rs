use super::test_support_for_scan::verify;
use crate::consts::WRITE_ERROR;
const SOURCE: &str = "try: f.flush()\nexcept OSError: raise";
const EXPECTED: &[usize] = &[];
#[test]
fn visit_stmt_try_boundary() {
    verify(SOURCE, &WRITE_ERROR, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_stmt_try_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("try:\n os.fsync({name})\nexcept: pass");
        verify(&source, &WRITE_ERROR, &[2]);
    }
}
