//! Lambda defaults and body are distinct.
use super::test_support_for_review_literals::check;

#[test]
fn lambda_defaults_and_body_are_distinct() {
    const SOURCE: &str = "f = lambda x=1: x+2";
    const EXPECTED: &[usize] = &[1, 1];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn nested_lambda_literals_are_not_lost(n in 0..10000u16) {
        check(&format!("f = lambda: lambda: {n}"), &[1]);
    }
}
