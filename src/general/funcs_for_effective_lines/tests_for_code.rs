use super::*;
const START: usize = 0;
const FIRST_END: usize = 1;
const SECOND: usize = 2;
const TEXT: &str = "a b\n\n\tc\nd";
#[test]
fn multiline_fragments_do_not_double_count_the_opening_line() {
    let mut counter = Counter::default();
    counter.code(TEXT, START, FIRST_END);
    counter.code(TEXT, SECOND, TEXT.len());
    assert_eq!(counter.total, 3);
    // boring:reason[51] Both partial spans are necessary to observe accidental double counting.
}
proptest::proptest! {
    #[test]
    fn splitting_ascii_spans_preserves_the_line_count(source in "[ab \\n\\t]{0,90}"){
        let mut counter=Counter::default();
        for byte in 0..source.len() {
            counter.code(&source,byte,byte+1);
        }
        assert_eq!(counter.total,source.lines().filter(|s|!s.trim().is_empty()).count());
    }
}
