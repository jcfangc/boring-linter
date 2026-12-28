use super::test_support_for_scan::verify;
use crate::consts::TREE;
const SOURCE: &str = "from other import rmtree\nrmtree(path)";
const EXPECTED: &[usize] = &[];
#[test]
fn name_boundary() {
    verify(SOURCE, &TREE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn name_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("import shutil as {name}\n{name}.rmtree(p)");
        verify(&source, &TREE, &[2]);
    }
}
