use super::test_support_for_scan::verify;
use crate::consts::DEFAULT;
const SOURCE: &str = "fn run(){{let p=PathBuf::new();}fs::remove_file(p)?;}";
const EXPECTED: &[usize] = &[];
#[test]
fn visit_block_boundary() {
    verify(SOURCE, &DEFAULT, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_block_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{{{let {name}=PathBuf::new();\nfs::remove_file({name})?;}}}}");
        verify(&source, &DEFAULT, &[2]);
    }
}
