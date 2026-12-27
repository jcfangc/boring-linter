use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "if a: pass\nelif b: pass\nelse:\n    if c: pass";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[4];

#[test]
fn elif_and_else_if() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn match_arms_share_depth(n in 0usize..12) {
        let source = format!("match a:\n    case 1:\n{n}        while b: pass\n    case _:\n        if c: pass", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+3,n+5]);
    }
}
