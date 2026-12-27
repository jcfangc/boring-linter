//! User-controlled text stays within its own terminal record.
use super::*;
#[test]
fn blocks_terminal_commands_and_unicode_separators() {
    assert_eq!(
        human_text("\x1b[31m\u{2028}\u{2029}", false),
        r"\u{1b}[31m\u{2028}\u{2029}"
    );
    assert_eq!(human_text(r"a\b", false), r"a\b");
}
proptest::proptest! {
    #[test]
    fn arbitrary_input_cannot_add_a_record(text in "(?s).{0,100}", escape in proptest::bool::ANY){
        let output=human_text(&text,escape);
        assert!(!output.chars().any(char::is_control));
        assert!(!output.contains(['\u{2028}','\u{2029}']));
    }
}
