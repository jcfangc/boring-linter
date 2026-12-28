use super::test_support_for_scan::verify;
use crate::consts::TREE;
const SOURCE: &str = "fn run(){erase(p)?;use std::fs::remove_dir_all as erase;}";
const EXPECTED: &[usize] = &[1];
#[test]
fn imports_boundary() {
    verify(SOURCE, &TREE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn imports_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{mod inner {{ use std::fs::remove_dir_all as {name}; fn f(){{{name}(\"x\")?;}}}}}}");
        verify(&source, &TREE, &[1]);
    }
}
