//! Bare and parameterized final are equivalent.
use super::test_support_for_review_literals::check;

#[test]
fn bare_and_parameterized_final_are_equivalent() {
    const SOURCE: &str = "from typing_extensions import Final\nx: Final = 1\ny: Final[int] = 2";
    const EXPECTED: &[usize] = &[];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn nested_final_does_not_qualify_the_outer_type(name in "Alias[a-z]{0,8}") {
        check(&format!("from typing import Final as {name}\nx: list[{name}[int]] = 7"), &[2]);
    }
}
