//! Function definition shadows an import.
use super::test_support_for_review_literals::check;

#[test]
fn function_definition_shadows_an_import() {
    const SOURCE: &str = "from typing import Final\ndef Final(): pass\nx: Final = 1";
    const EXPECTED: &[usize] = &[3];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn defaults_and_decorators_are_both_reviewed(n in 0..10000u16) {
        check(&format!("@wrap({n})\ndef f(x={n}): pass"), &[1,2]);
    }
}
