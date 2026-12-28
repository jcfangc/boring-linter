use super::test_support_for_scan::verify;
use crate::consts::TREE;
const SOURCE: &str = "from shutil import rmtree\nrmtree(p)";
const EXPECTED: &[usize] = &[2];
#[test]
fn visit_stmt_import_from_boundary() {
    verify(SOURCE, &TREE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_stmt_import_from_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("from shutil import rmtree as {name}\n{name}(p)");
        verify(&source, &TREE, &[2]);
    }
}
