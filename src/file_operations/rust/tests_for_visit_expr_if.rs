use super::test_support_for_scan::verify;
use crate::consts::REOPEN;
const SOURCE: &str = "fn run(){if p.exists(){} fs::remove_file(p)?;}";
const EXPECTED: &[usize] = &[];
#[test]
fn visit_expr_if_boundary() {
    verify(SOURCE, &REOPEN, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_expr_if_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{if {name}.is_file(){{return;}}\nfs::remove_file({name})?;}}");
        verify(&source, &REOPEN, &[2]);
    }
}
