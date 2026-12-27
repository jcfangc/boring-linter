use super::test_support_for_check_module_paths::verify;
const SOURCE: &str = "#[cfg_attr(path=\"name\",allow(dead_code))] mod x;";
const EXPECTED: &[usize] = &[];
#[test]
fn predicate_is_not_an_override() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn predicate_commas_are_not_separators(name in "item_[a-z]{1,8}") {
        let source = format!("#[cfg_attr(any(test,{name}),allow(dead_code),\npath=\"{name}.rs\",)] mod {name};");
        verify(&source, &[2]);
    }
}
