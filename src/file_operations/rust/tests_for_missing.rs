use super::test_support_for_scan::verify;
use crate::consts::DEFAULT;
const SOURCE: &str = "fn run(){fs::remove_file(option.unwrap_or_default())?;}";
const EXPECTED: &[usize] = &[1];
#[test]
fn missing_boundary() {
    verify(SOURCE, &DEFAULT, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn missing_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{fs::remove_file({name}.unwrap_or_else(PathBuf::new))?;}}");
        verify(&source, &DEFAULT, &[1]);
    }
}
