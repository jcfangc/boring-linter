use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "fn run(){std::fs::rename(a,b)?;}";
const EXPECTED: &[usize] = &[1];
#[test]
fn operation_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn operation_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{std::fs::copy(src,{name})?;}}");
        verify(&source, &OVERWRITE, &[1]);
    }
}
