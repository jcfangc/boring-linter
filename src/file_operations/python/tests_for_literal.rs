use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "s=\"wb\"\ns=\"rb\"\nopen(p,s)";
const EXPECTED: &[usize] = &[];
#[test]
fn literal_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn literal_inside_named_operation(name in "input_[a-z]{1,8}") {
        let source = format!("s=\"wb\"\nopen({name},s)");
        verify(&source,&crate::consts::OVERWRITE,&[2]);
    }
}
