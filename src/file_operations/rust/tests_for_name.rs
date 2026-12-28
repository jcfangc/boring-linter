use super::test_support_for_scan::verify;
use crate::consts::TREE;
const SOURCE: &str = "fn run(){use other::fs;fs::remove_dir_all(p)?;}";
const EXPECTED: &[usize] = &[];
#[test]
fn name_boundary() {
    verify(SOURCE, &TREE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn name_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{use other::fs as {name};{name}::remove_dir_all(p)?;}}");
        verify(&source, &TREE, &[]);
    }
}
