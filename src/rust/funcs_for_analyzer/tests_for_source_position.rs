//! Syntax spans count scalar values and LSP counts UTF-16 code units.
use super::*;
use proc_macro2::LineColumn;

#[test]
fn astral_characters_count_twice() {
    assert_eq!(
        source_position("first\r\n中文😀x", LineColumn { line: 2, column: 3 }),
        Position {
            line: 1,
            character: 4
        }
    );
}

proptest::proptest! {
    #[test]
    fn matches_utf16_prefix_length(prefix in "[^\\r\\n]{0,40}", n in 0usize..12) {
        let source = format!("{}{}tail", "head\n".repeat(n), prefix);
        let position = source_position(
            &source,
            LineColumn {
                line: n + 1,
                column: prefix.chars().count(),
            },
        );
        assert_eq!(position.line, n as u64);
        assert_eq!(position.character, prefix.encode_utf16().count() as u64);
    }
}
