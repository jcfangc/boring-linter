use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "for x in xs: pass\nelse:\n    if c: pass";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[3];

#[test]
fn loop_else_adds_one_level() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn async_with_is_transparent(n in 0usize..12) {
        let source = format!("async def f():\n    async for x in xs:\n        async with lock:\n{n}            if c: pass", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+4]);
    }
}
