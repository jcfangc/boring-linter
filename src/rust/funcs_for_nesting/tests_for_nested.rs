use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "fn f(){if a {loop{}}\nif b{while c{}}}";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[1, 2];

#[test]
fn siblings_restore_depth() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn do_not_repeat_deeper_crossings(n in 0usize..12) {
        let source = format!("fn f(){{loop{{\n{n}while a{{\nif c{{}}}}}}}}", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+2]);
    }
}
