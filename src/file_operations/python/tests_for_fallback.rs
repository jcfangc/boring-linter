use super::test_support_for_scan::verify;
use crate::consts::DEFAULT;
const SOURCE: &str = "Path(os.getenv(\"ROOT\",\"out\"))";
const EXPECTED: &[usize] = &[];
#[test]
fn fallback_boundary() {
    verify(SOURCE, &DEFAULT, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn fallback_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("Path(os.getenv(\"{name}\", \"\"))");
        verify(&source, &DEFAULT, &[1]);
    }
}
