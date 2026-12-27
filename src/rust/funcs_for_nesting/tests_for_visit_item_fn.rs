use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "fn outer(){if a{fn inner(){if b{}}}}";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[];

#[test]
fn independent_local_function() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn local_body_has_own_limit(n in 0usize..12) {
        let source = format!("fn outer(){{if a{{fn inner(){{if b{{\n{n}loop{{}}}}}}}}}}", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+2]);
    }
}
