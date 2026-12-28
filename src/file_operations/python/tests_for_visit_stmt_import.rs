use super::test_support_for_scan::verify;
use crate::consts::TREE;
const SOURCE: &str = "import shutil as archive\narchive.rmtree(p)";
const EXPECTED: &[usize] = &[2];
#[test]
fn visit_stmt_import_boundary() {
    verify(SOURCE, &TREE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_stmt_import_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("import os, shutil as {name}\n{name}.rmtree(p)");
        verify(&source, &TREE, &[2]);
    }
}
