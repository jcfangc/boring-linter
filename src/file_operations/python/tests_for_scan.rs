use super::test_support_for_scan::verify;
use crate::consts::TREE;
const SOURCE: &str = "\"shutil.rmtree(root)\"";
const EXPECTED: &[usize] = &[];
#[test]
fn scan_boundary() {
    verify(SOURCE, &TREE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn scan_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("# comment\r\nshutil.rmtree({name})");
        verify(&source, &TREE, &[2]);
    }
}
