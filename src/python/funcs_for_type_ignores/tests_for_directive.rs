use super::*;
const NOTE: &str = "# noqa: ANN401 # pyright: ignore[reportAny]";
const PROSE: &str = "# explain type: ignore";
const UNRELATED: &str = "# type: ignoreSomething";
#[test]
fn a_secondary_tool_has_its_own_section() {
    assert_eq!(directive(NOTE), Some(PYRIGHT_DIRECTIVE));
    assert_eq!(directive(PROSE), None);
    assert_eq!(directive(UNRELATED), None);
}
proptest::proptest! {
    #[test]
    fn bracketed_codes_preserve_the_checker(tool in "type|pyright", codes in "[a-zA-Z0-9_-]{1,16}",pad in "[ \\t]{0,9}") {
        let text=format!("#{pad}{tool}:{pad}ignore[{codes}]");
        assert_eq!(directive(&text).unwrap(),format!("{tool}: ignore"));
    }
}
