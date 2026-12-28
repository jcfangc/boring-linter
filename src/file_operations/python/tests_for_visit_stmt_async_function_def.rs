use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "async def f(): p.write_text(s)";
const EXPECTED: &[usize] = &[1];
#[test]
fn visit_stmt_async_function_def_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_stmt_async_function_def_preserves_locations_under_renaming(name in "input_[a-z]{1,9}") {
        let source = format!("async def {name}():\n os.replace(a,b)");
        verify(&source, &OVERWRITE, &[2]);
    }
}
