use super::*;
#[test]
fn ambiguous_or_empty_prefix_never_decides() {
    assert_eq!(boolean_option(" O "), None);
    assert_eq!(boolean_option(" "), None);
    assert_eq!(boolean_option("on"), Some(true));
    assert_eq!(boolean_option("of"), Some(false));
    assert_eq!(boolean_option("0"), Some(false));
    assert_eq!(boolean_option("1"), Some(true));
}
proptest::proptest! {
    #[test]
    fn all_unique_prefixes_are_case_insensitive(length in 1usize..=5, padding in 0usize..10) {
        let spaces = " ".repeat(padding);
        let negative = &"FALSE"[..length];
        let positive = &"TRUE"[..length.min(4)];
        assert_eq!(boolean_option(&format!("{spaces}{negative} ")), Some(false));
        assert_eq!(boolean_option(&format!(" {positive}{spaces}")), Some(true));
    }
}
