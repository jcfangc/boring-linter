use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "fn run(){opts.truncate(true).create_new(true).open(p)?;}";
const EXPECTED: &[usize] = &[];
#[test]
fn option_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn option_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{{name}.truncate(true).truncate(false).open(p)?;}}");
        verify(&source, &OVERWRITE, &[]);
    }
}
