use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "fn f(){if a {trait T {fn x(); fn f(){loop{}}}}}";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[];

#[test]
fn required_and_default() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn default_method_gets_own_limit(n in 0usize..12) {
        let source = format!("fn f(){{if a {{trait T {{fn f(){{while b{{\n{n}loop{{}}}}}}}}}}}}", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+2]);
    }
}
