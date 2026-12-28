use super::test_support_for_scan::verify;
use crate::consts::TREE;
const SOURCE: &str = "match x:\n case _: shutil.rmtree(p)";
const EXPECTED: &[usize] = &[2];
#[test]
fn visit_match_case_boundary() {
    verify(SOURCE, &TREE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_match_case_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("match {name}:\n case _:\n  shutil.rmtree({name})");
        verify(&source, &TREE, &[3]);
    }
}
