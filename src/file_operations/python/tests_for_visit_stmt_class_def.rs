use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "class T:\n open(p,\"w\")";
const EXPECTED: &[usize] = &[2];
#[test]
fn visit_stmt_class_def_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_stmt_class_def_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("class {name}:\n open(p,\"w\")");
        verify(&source, &OVERWRITE, &[2]);
    }
}
