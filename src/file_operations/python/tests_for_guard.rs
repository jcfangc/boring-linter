use super::test_support_for_scan::verify;
use crate::consts::REOPEN;
const SOURCE: &str = "if path.is_file(): path.open(\"x\")";
const EXPECTED: &[usize] = &[];
#[test]
fn guard_boundary() {
    verify(SOURCE, &REOPEN, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn guard_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("if not os.path.exists({name}):\n open({name},\"w\")");
        verify(&source, &REOPEN, &[2]);
    }
}
