//! Indentation checks slice from the most recent line boundary.
use super::SourceLines;
const TEXT: &str = "\n  语";
#[test]
fn offsets_in_the_same_line_share_a_start() {
    let index = SourceLines::new(TEXT);
    assert_eq!(index.start(0), 0);
    assert_eq!(index.start(3), 1);
    assert_eq!(index.start(TEXT.len()), 1);
}
proptest::proptest! {
    #[test]
    fn prefix_from_start_is_the_last_segment(prefix in "[云a \n]{0,80}"){
        let index=SourceLines::new(&prefix);
        let start=index.start(prefix.len());
        proptest::prop_assert_eq!(&prefix[start..],prefix.rsplit('\n').next().unwrap());
    }
}
