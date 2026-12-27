use super::test_support_for_check_nesting::verify;
const SOURCE: &str = "fn f(){for x in (if a {b} else {c}) {\nmatch x {_=>()}}}";
const LIMIT: usize = 1;
const EXPECTED: &[usize] = &[2];

#[test]
fn initializer_evaluated_before_loop() {
    verify(SOURCE, LIMIT, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn label_not_keyword(n in 0usize..12) {
        let source = format!("fn f(){{while a {{'label:\n{n}loop {{break 'label;}}}}}}", n = "\n".repeat(n));
        verify(&source, LIMIT, &[n+2]);
    }
}
