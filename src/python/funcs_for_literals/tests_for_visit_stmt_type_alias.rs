//! Type aliases bind names without making annotation literals executable.
use super::test_support_for_review_literals::check;

#[test]
fn alias_replaces_the_imported_qualifier() {
    const SOURCE: &str = "from typing import Final\ntype Final = Literal[42]\nvalue: Final = 17";
    const EXPECTED: &[usize] = &[3];
    check(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn type_metadata_is_not_a_runtime_literal(n in 0..1000u16) {
        check(&format!("type Code = Literal[{n}]\nvalue = {n}"), &[2]);
    }
}
