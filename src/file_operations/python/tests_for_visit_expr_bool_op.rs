use super::test_support_for_scan::verify;
use crate::consts::DEFAULT;
const SOURCE: &str = "p=cfg or safe";
const EXPECTED: &[usize] = &[];
#[test]
fn visit_expr_bool_op_boundary() {
    verify(SOURCE, &DEFAULT, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_expr_bool_op_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("p={name} or Path.cwd()");
        verify(&source, &DEFAULT, &[1]);
    }
}
