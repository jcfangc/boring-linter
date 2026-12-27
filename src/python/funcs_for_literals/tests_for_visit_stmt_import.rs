//! An unrelated import can shadow typing.
use super::test_support_for_review_literals::check;

#[test]
fn an_unrelated_import_can_shadow_typing() {
    const SOURCE: &str = "import typing as t\nimport other as t\nx: t.Final = 1";
    const EXPECTED: &[usize] = &[3];
    check(SOURCE, EXPECTED);
}

proptest::proptest! {
    #[test]
    fn aliased_enum_module_authorizes_members(name in "Alias[a-z]{0,8}") {
        check(&format!("import enum as {name}\nclass C({name}.Enum):\n    first = 1"), &[]);
    }
}
