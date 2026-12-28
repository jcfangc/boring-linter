use super::test_support_for_scan::verify;
use crate::consts::WRITE_ERROR;
const SOURCE: &str = "try: out.flush()\nexcept ValueError: pass";
const EXPECTED: &[usize] = &[];
#[test]
fn catches_io_boundary() {
    verify(SOURCE, &WRITE_ERROR, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn catches_io_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("try: {name}.flush()\nexcept (ValueError, OSError): pass");
        verify(&source, &WRITE_ERROR, &[1]);
    }
}
