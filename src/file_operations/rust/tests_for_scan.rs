use super::test_support_for_scan::verify;
use crate::consts::TREE;
const SOURCE: &str = "fn run(){let s=\"fs::remove_dir_all(x)\";}";
const EXPECTED: &[usize] = &[];
#[test]
fn scan_boundary() {
    verify(SOURCE, &TREE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn scan_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{\nstd::fs::remove_dir_all({name})?;}}");
        verify(&source, &TREE, &[2]);
    }
}
