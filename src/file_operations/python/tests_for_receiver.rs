use super::test_support_for_scan::verify;
use crate::consts::REOPEN;
const SOURCE: &str = "if p.exists(): q.unlink()";
const EXPECTED: &[usize] = &[];
#[test]
fn receiver_boundary() {
    verify(SOURCE, &REOPEN, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn receiver_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("if {name}.is_file():\n {name}.unlink()");
        verify(&source, &REOPEN, &[2]);
    }
}
