//! Loading a qualifier preserves it but deleting does not.
use super::test_support_for_review_literals::check;

#[test]
fn loading_a_qualifier_preserves_it_but_deleting_does_not() {
    const SOURCE: &str =
        "from typing import Final\nf(Final)\nx: Final = 1\ndel Final\ny: Final = 2";
    const EXPECTED: &[usize] = &[5];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn loop_targets_shadow_imported_names(name in "Alias[a-z]{0,8}") {
        check(&format!("from typing import Final as {name}\nfor {name} in items:\n    x: {name} = 1"), &[3]);
    }
}
