use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "fn f(){if a {impl A {fn f(){loop{}}}}}";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[];

#[test]
fn local_impl_starts_fresh() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn impl_method_counts_its_own_loops(n in 0usize..12) {
        let source = format!("fn f(){{if a {{impl A {{fn f(){{loop{{\n{n}if b{{}}}}}}}}}}}}", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+2]);
    }
}
