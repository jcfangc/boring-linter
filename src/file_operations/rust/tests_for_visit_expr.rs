use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "fn run(){let r=File::create(path);}";
const EXPECTED: &[usize] = &[1];
#[test]
fn visit_expr_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_expr_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{let r=fs::write({name},data);}}");
        verify(&source, &OVERWRITE, &[1]);
    }
}
