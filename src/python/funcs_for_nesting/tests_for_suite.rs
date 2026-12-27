use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "if a:\n    def run():\n        while b: pass\n    if c: pass";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[4];

#[test]
fn nested_function_is_fresh() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn parallel_loops(n in 0usize..12) {
        let source = format!("if a:\n{n}    for x in xs: pass\n    while b: pass", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+2,n+3]);
    }
}
