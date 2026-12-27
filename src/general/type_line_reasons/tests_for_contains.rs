//! Comments must be authentic and apply to exactly one rule at the target.
use super::*;
const SOURCE: &str = "-- boring:reason[82] refresh derived values\nINSERT";
#[test]
fn ignores_text_not_seen_by_the_lexer() {
    let empty = LineReasons::new(SOURCE, std::iter::empty());
    assert!(!empty.contains(2, 82));
}
proptest::proptest! {
    #[test]
    fn no_cross_rule_or_cross_line_grants(number in 1..=u16::MAX,line in 0..5usize){
        let reasons=LineReasons::new(SOURCE,std::iter::once(1));
        assert_eq!(reasons.contains(line,number),line==2 && number==82);
        assert!(reasons.contains(2,82));
    }
}
