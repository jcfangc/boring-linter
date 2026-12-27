use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "if ready:\r\n    while active: pass";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[2];

#[test]
fn normalize_crlf() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn first_excess_level(limit in 0usize..8) {
        let source = (0..limit+3).fold(String::new(), |text, i| format!("{text}{}if a:\n", "    ".repeat(i)));
        let source = format!("{source}{}pass", "    ".repeat(limit+3));
        verify(&source, limit, &[limit + 1]);
    }
}
