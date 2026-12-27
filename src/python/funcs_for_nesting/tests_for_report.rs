use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "while a:\n    if b:\n        if c: pass";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[2];

#[test]
fn nested_path_reports_once() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn multibyte_source_maps_to_physical_line(n in 0usize..12) {
        let source = format!("if 变量:\n{n}    if other: pass", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+2]);
    }
}
