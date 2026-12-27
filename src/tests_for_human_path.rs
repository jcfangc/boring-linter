//! Literal escape sequences in filenames must remain distinguishable.
use super::*;
#[test]
fn newline_and_backslash_n_differ() {
    assert_eq!(human_path(Path::new("a\nb")), r"a\nb");
    assert_eq!(human_path(Path::new(r"a\nb")), r"a\\nb");
}
proptest::proptest! {
    #[test]
    fn printable_unicode_around_path_separators_is_preserved(left in "[a-z一-龥]{1,12}", right in "[0-9a-z]{1,12}"){
        let path=format!("{left}\\{right}");
        assert_eq!(human_path(Path::new(&path)),format!("{left}\\\\{right}"));
    }
}
