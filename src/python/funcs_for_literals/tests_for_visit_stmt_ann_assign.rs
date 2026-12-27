//! Annotation without value preserves prior binding.
use super::test_support_for_review_literals::check;

#[test]
fn annotation_without_value_preserves_prior_binding() {
    const SOURCE: &str = "from typing import Final\nFinal: object\nx: Final = 3";
    const EXPECTED: &[usize] = &[];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn attribute_final_is_not_a_simple_declaration(n in 0..10000u16) {
        check(&format!("from typing import Final\nobj.x: Final = {n}"), &[2]);
    }
}
