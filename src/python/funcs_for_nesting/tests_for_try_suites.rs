use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "if a:\n    try:\n        if b: pass\n    except E:\n        if c: pass\n    else:\n        if d: pass\n    finally:\n        if e: pass";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[3, 5, 7, 9];

#[test]
fn handlers_and_finally_keep_depth() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn exception_groups_also_keep_depth(n in 0usize..12) {
        let source = format!("if a:\n    try: pass\n    except* E:\n{n}        while b: pass", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+4]);
    }
}
