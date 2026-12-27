//! Mapping capture invalidates the qualifier.
use super::test_support_for_review_literals::check;

#[test]
fn mapping_capture_invalidates_the_qualifier() {
    const SOURCE: &str =
        "from typing import Final as Final\nmatch data:\n    case {**Final}:\n        x: Final = 1";
    const EXPECTED: &[usize] = &[4];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn unrelated_captures_preserve_the_qualifier(name in "Alias[a-z]{0,8}") {
        check(&format!("from typing import Final as Final\nmatch data:\n    case {{**{name}}}:\n        x: Final = 1"), &[]);
    }
}
