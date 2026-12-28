use super::test_support_for_scan::verify;
use crate::consts::REOPEN;
const SOURCE: &str = "if p.exists(): pass\np.unlink()";
const EXPECTED: &[usize] = &[];
#[test]
fn body_boundary() {
    verify(SOURCE, &REOPEN, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn body_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("def f({name}):\n if not {name}.exists(): return\n {name}.unlink()");
        verify(&source, &REOPEN, &[3]);
    }
}
