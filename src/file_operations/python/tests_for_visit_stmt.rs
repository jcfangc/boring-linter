use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "MODE: Final = \"wb\"\nopen(p,MODE)";
const EXPECTED: &[usize] = &[2];
#[test]
fn visit_stmt_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_stmt_inside_named_operation(name in "input_[a-z]{1,8}") {
        let source = format!("{name}=\"w\"\np.open(mode={name})");
        verify(&source,&crate::consts::OVERWRITE,&[2]);
    }
}
