use super::test_support_for_scan::verify;
use crate::consts::REOPEN;
const SOURCE: &str = "if x.p.exists(): y.p.unlink()";
const EXPECTED: &[usize] = &[];
#[test]
fn identity_boundary() {
    verify(SOURCE, &REOPEN, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn identity_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("if {name}.p.exists(): {name}.p.unlink()");
        verify(&source, &REOPEN, &[1]);
    }
}
