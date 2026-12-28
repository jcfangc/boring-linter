use super::test_support_for_scan::verify;
use crate::consts::OVERWRITE;
const SOURCE: &str = "f(cb=lambda: p.write_bytes(b\"x\"))";
const EXPECTED: &[usize] = &[1];
#[test]
fn visit_keyword_boundary() {
    verify(SOURCE, &OVERWRITE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn visit_keyword_inside_named_operation(name in "input_[a-z]{1,8}") {
        let source = format!("f(action=shutil.rmtree({name}))");
        verify(&source,&crate::consts::TREE,&[1]);
    }
}
