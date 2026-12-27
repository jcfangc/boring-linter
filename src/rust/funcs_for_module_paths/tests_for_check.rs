use super::test_support_for_check_module_paths::verify;
const SOURCE: &str = "#[r#path=\"alt.rs\"] mod m;";
const EXPECTED: &[usize] = &[1];
#[test]
fn raw_identifier_is_normalized() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn nested_conditionals(name in "item_[a-z]{1,8}") {
        let source = format!("#[cfg_attr(test,cfg_attr({name},\npath=\"{name}.rs\"))] mod {name};");
        verify(&source, &[2]);
    }
}
