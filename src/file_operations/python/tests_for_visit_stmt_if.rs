use super::test_support_for_scan::verify;
use crate::consts::REOPEN;
const SOURCE: &str = "if p.exists(): pass\nelse: p.write_text(s)";
const EXPECTED: &[usize] = &[2];
#[test]
fn visit_stmt_if_boundary() {
    verify(SOURCE, &REOPEN, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_stmt_if_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("if {name}.is_dir():\n shutil.rmtree({name})");
        verify(&source, &REOPEN, &[2]);
    }
}
