//! Keyword expansion is an expression.
use super::test_support_for_review_literals::check;

#[test]
fn keyword_expansion_is_an_expression() {
    const SOURCE: &str = "f(**dict(a=2))";
    const EXPECTED: &[usize] = &[1];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn multiple_keywords_keep_distinct_hits(n in 0..10000u16) {
        check(&format!("f(a={n}, b={n})"), &[1,1]);
    }
}
