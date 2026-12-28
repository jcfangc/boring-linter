use super::test_support_for_scan::verify;
use crate::consts::DELETE_ERROR;
const SOURCE: &str = "try:\n def f(): os.remove(p)\nexcept OSError: pass";
const EXPECTED: &[usize] = &[];
#[test]
fn nested_boundary() {
    verify(SOURCE, &DELETE_ERROR, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn nested_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("def f({name}):\n try: {name}.unlink()\n except OSError: pass");
        verify(&source, &DELETE_ERROR, &[2]);
    }
}
