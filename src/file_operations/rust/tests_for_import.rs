use super::test_support_for_scan::verify;
use crate::consts::TREE;
const SOURCE: &str = "fn run(){use std::fs::{self,remove_dir_all as erase};erase(p)?;}";
const EXPECTED: &[usize] = &[1];
#[test]
fn import_boundary() {
    verify(SOURCE, &TREE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn import_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{use std::fs as {name};\n{name}::remove_dir_all(p)?;}}");
        verify(&source, &TREE, &[2]);
    }
}
