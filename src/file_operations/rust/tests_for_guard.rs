use super::test_support_for_scan::verify;
use crate::consts::REOPEN;
const SOURCE: &str = "fn run(){if !p.exists(){File::create_new(p)?;}}";
const EXPECTED: &[usize] = &[];
#[test]
fn guard_boundary() {
    verify(SOURCE, &REOPEN, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn guard_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("fn run(){{if !{name}.exists(){{\n File::create({name})?;}}}}");
        verify(&source, &REOPEN, &[2]);
    }
}
