use super::test_support_for_scan::verify;
use crate::consts::TREE;
const SOURCE: &str = "def f():\n shutil.rmtree(p)";
const EXPECTED: &[usize] = &[2];
#[test]
fn visit_stmt_function_def_boundary() {
    verify(SOURCE, &TREE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_stmt_function_def_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("def {name}():\n shutil.rmtree(p)");
        verify(&source, &TREE, &[2]);
    }
}
