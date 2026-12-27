use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "fn f(){if a{} else if b{} else {\nif c{}}}";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[2];

#[test]
fn chained_condition_is_peer() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn else_block_adds_depth(n in 0usize..12) {
        let source = format!("fn f(){{if a{{}} else {{\n{n}if b{{}}}}}}", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+2]);
    }
}
