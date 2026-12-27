use super::*;
#[test]
fn separators_and_empty_names_are_ambiguous() {
    assert!(!representable(""));
    assert!(!representable("a__b"));
    assert!(representable("苹果_1"));
}
proptest::proptest! {
    #[test]
    fn embedded_path_separators_are_rejected(prefix in "[a-z]{0,9}", suffix in "[a-z]{0,9}", sep in proptest::sample::select(vec![".", "/", "__", "\\", "\0"])) {
        assert!(!representable(&format!("{prefix}{sep}{suffix}")));
    }
}
