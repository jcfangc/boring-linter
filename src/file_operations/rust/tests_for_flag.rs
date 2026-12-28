use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "fn run(){opts.truncate(false).open(p)?;}";
const EXPECTED: &[usize] = &[];
#[test]
fn flag_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn flag_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{{name}.truncate(true).open(p)?;}}");
        verify(&source, &OVERWRITE, &[1]);
    }
}
