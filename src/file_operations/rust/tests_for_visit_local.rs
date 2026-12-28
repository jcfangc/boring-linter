use super::test_support_for_scan::verify;
use crate::consts::DEFAULT;
const SOURCE: &str = "fn run(){let path=PathBuf::new();let path=valid;fs::remove_dir(path)?;}";
const EXPECTED: &[usize] = &[];
#[test]
fn visit_local_boundary() {
    verify(SOURCE, &DEFAULT, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_local_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{let {name}=PathBuf::from(\"\");fs::remove_dir({name})?;}}");
        verify(&source, &DEFAULT, &[1]);
    }
}
