use super::indentation_level;
use std::num::NonZeroUsize;
#[test]
fn rejects_code_in_indent() {
    assert_eq!(indentation_level(" \tx", NonZeroUsize::MIN), None);
}
proptest::proptest! {
    #[test]
    fn partial_spaces_accumulate(width in 1usize..16, levels in 0usize..10, tabs in 0usize..8) {
        let prefix = format!("{}{}{}", " ".repeat(width - 1), "\t".repeat(tabs), " ".repeat(width * levels));
        assert_eq!(indentation_level(&prefix, NonZeroUsize::new(width).unwrap()), Some(levels + tabs));
    }
}
