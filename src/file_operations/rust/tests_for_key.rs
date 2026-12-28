use super::test_support_for_scan::verify;
use crate::consts::REOPEN;
const SOURCE: &str = "fn run(){if a.path.exists(){fs::remove_file(b.path)?;}}";
const EXPECTED: &[usize] = &[];
#[test]
fn key_boundary() {
    verify(SOURCE, &REOPEN, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn key_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{if {name}.path.exists(){{\nfs::remove_file(&{name}.path)?;}}}}");
        verify(&source, &REOPEN, &[2]);
    }
}
