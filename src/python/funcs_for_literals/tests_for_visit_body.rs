//! Only the first string is documentation.
use super::test_support_for_review_literals::check;

#[test]
fn only_the_first_string_is_documentation() {
    const SOURCE: &str = "'doc'\n'other'\nclass C:\n    'doc'\n    'other'";
    const EXPECTED: &[usize] = &[2, 5];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn later_strings_are_always_reviewed(n in 1..15usize) {
        let text = "'text'\n".repeat(n);
        let expected = (2..=n).collect::<Vec<_>>();
        check(&text, &expected);
    }
}
