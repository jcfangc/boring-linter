//! Keep a sentinel for empty input and the line after a trailing newline.
use super::SourceLines;
#[test]
fn starts_are_byte_offsets() {
    assert_eq!(SourceLines::new("云\n\nx").starts, [0, 4, 5]);
    assert_eq!(SourceLines::new("").starts, [0]);
}
proptest::proptest! {
    #[test]
    fn every_line_after_the_first_follows_a_newline(text in "[ab云\n]{0,90}"){
        let index=SourceLines::new(&text);
        proptest::prop_assert_eq!(index.starts.len(), text.split('\n').count());
        proptest::prop_assert!(index.starts.windows(2).all(|pair|pair[0]<pair[1] && text.as_bytes()[pair[1]-1]==b'\n'));
    }
}
