//! Boolean none and ellipsis are not candidates.
use super::test_support_for_review_literals::check;

#[test]
fn boolean_none_and_ellipsis_are_not_candidates() {
    const SOURCE: &str = "call(True, None, ..., b'abc', 2j)";
    const EXPECTED: &[usize] = &[1, 1];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn bytes_and_strings_remain_distinct_sites(word in "[a-z]{0,10}") {
        check(&format!("f(b'{word}', '{word}')"), &[1,1]);
    }
}
