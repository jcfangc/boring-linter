use super::test_support_for_check_module_paths::verify;
const SOURCE: &str = "mod outer {\n#[path=\"alt.rs\"] mod inner;}";
const EXPECTED: &[usize] = &[2];
#[test]
fn nested_modules_are_visited() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn non_module_attribute_is_ignored(name in "item_[a-z]{1,8}") {
        let source = format!("#[path=\"{name}\"] fn {name}() {{}}");
        verify(&source, &[]);
    }
}
