use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "os.open(p,os.O_CREAT|os.O_EXCL|os.O_TRUNC)";
const EXPECTED: &[usize] = &[];
#[test]
fn has_flag_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn has_flag_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("os.open({name},os.O_WRONLY|os.O_TRUNC)");
        verify(&source, &OVERWRITE, &[1]);
    }
}
