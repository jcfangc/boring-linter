//! A newline belongs to the line it terminates.
use super::SourceLines;
const TEXT: &str = "é\n";
#[test]
fn trailing_newline_advances_only_at_eof() {
    let index = SourceLines::new(TEXT);
    assert_eq!(index.line(2), 1);
    assert_eq!(index.line(3), 2);
}
proptest::proptest! {
    #[test]
    fn line_equals_number_of_preceding_breaks_plus_one(prefix in "[云a\n]{0,80}",suffix in "[b\n]{0,25}"){
        let index=SourceLines::new(&format!("{prefix}{suffix}"));
        proptest::prop_assert_eq!(index.line(prefix.len()),prefix.matches('\n').count()+1);
    }
}
