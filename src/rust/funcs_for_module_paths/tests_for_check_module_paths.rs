use super::test_support_for_check_module_paths::verify;
const SOURCE: &str = "const S:&str=\"path\";";
const EXPECTED: &[usize] = &[];
#[test]
fn strings_are_not_attributes() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn real_override_is_reported(name in "item_[a-z]{1,8}") {
        let source = format!("#[path=\"{name}.rs\"] mod {name};");
        verify(&source, &[1]);
    }
}
