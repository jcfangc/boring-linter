use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "fn f(){while a {fn g(){if b {}}\nif c {}}}";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[2];

#[test]
fn outer_level_restored() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn closure_and_parent_report_independently(n in 0usize..12) {
        let source = format!("fn f(){{if a {{let g=||{{if b {{\n{n}while c {{}}}}}};\nloop {{}}}}}}", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+2,n+3]);
    }
}
