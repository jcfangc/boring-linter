use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "a.replace(\"x\",\"y\")";
const EXPECTED: &[usize] = &[];
#[test]
fn operation_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn operation_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("{name}.write_bytes(data)");
        verify(&source, &OVERWRITE, &[1]);
    }
}
