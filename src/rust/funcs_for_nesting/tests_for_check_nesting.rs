use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "fn f(){if a {if b {} while c {}}}";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[1];

#[test]
fn same_line_once() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn only_first_crossing(limit in 0usize..8) {
        let source = format!("fn f() {{\n{}{} }}", "if true {\n".repeat(limit + 3), "}".repeat(limit + 3));
        verify(&source, limit, &[limit + 2]);
    }
}
