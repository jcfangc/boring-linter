use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "fn f(){loop{let _=|| if a {};}}";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[];

#[test]
fn fresh_closure() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn async_closure_does_not_leak_depth(n in 0usize..12) {
        let source = format!("fn f(){{loop{{let _=async || if a {{}};\n{n}if b{{}}}}}}", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+2]);
    }
}
