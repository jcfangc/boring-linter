//! An unrelated attribute cannot authorize final.
use super::test_support_for_review_literals::check;

#[test]
fn an_unrelated_attribute_cannot_authorize_final() {
    const SOURCE: &str = "import typing as t\nx: t.Other = 1\ny: t.Final = 2";
    const EXPECTED: &[usize] = &[2];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn only_the_imported_module_qualifies(name in "Alias[a-z]{0,8}") {
        check(&format!("import typing as {name}\nx: {name}.Final = 4\ny: other.Final = 5"), &[3]);
    }
}
