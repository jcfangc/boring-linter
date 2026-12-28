use super::test_support_for_scan::verify;
use crate::consts::WRITE_ERROR;
const SOURCE: &str = "fn run(){out.flush()?;}";
const EXPECTED: &[usize] = &[];
#[test]
fn discarded_boundary() {
    verify(SOURCE, &WRITE_ERROR, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn discarded_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{let _={name}.flush();}}");
        verify(&source, &WRITE_ERROR, &[1]);
    }
}
