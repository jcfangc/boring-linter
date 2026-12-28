use super::test_support_for_scan::verify;
use crate::consts::TREE;
const SOURCE: &str = "fn run(){mod x{fn f(){std::fs::remove_dir_all(p)?;}}}";
const EXPECTED: &[usize] = &[1];
#[test]
fn visit_item_mod_boundary() {
    verify(SOURCE, &TREE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_item_mod_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{mod {name} {{fn f(){{\nfs::remove_dir_all(p)?;}}}}}}");
        verify(&source, &TREE, &[2]);
    }
}
