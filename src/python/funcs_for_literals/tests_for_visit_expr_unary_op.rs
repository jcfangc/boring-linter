//! Unary sign reports its own line.
use super::test_support_for_review_literals::check;

#[test]
fn unary_sign_reports_its_own_line() {
    const SOURCE: &str = "x = -(\n    42\n)";
    const EXPECTED: &[usize] = &[1];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn signed_values_are_not_counted_twice(n in 0..10000u16) {
        check(&format!("x = -{n} + +{n}"), &[1,1]);
    }
}
