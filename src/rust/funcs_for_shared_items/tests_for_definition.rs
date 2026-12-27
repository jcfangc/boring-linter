//! Definition identity uses the identifier start, independent of attributes.
use super::test_support_for_check_shared_items::*;
const TEXT: &str = "#[doc=\"😀\"] const NAME:u8=1;";

#[test]
fn identifier_after_an_astral_character() {
    let file = source(TEXT);
    assert_eq!(
        file.definition(&file.items.constants[0]).position,
        at(TEXT, "NAME")
    );
}

proptest::proptest! {
    #[test]
    fn declaration_line_is_zero_based(n in 0usize..12, name in "NAME[A-Z]{0,10}") {
        let file = source(&format!("{}const {name}:u8=0;", "\n".repeat(n)));
        let symbol = file.definition(&file.items.constants[0]);
        assert_eq!(symbol.position.line, n as u64);
        assert_eq!(symbol.position.character, 6);
    }
}
