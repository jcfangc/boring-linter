use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "open(p, \"xb\")";
const EXPECTED: &[usize] = &[];
#[test]
fn text_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn text_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("open({name}, mode=\"w+\")");
        verify(&source, &OVERWRITE, &[1]);
    }
}
