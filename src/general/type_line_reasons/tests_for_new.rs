//! A block is uninterrupted only at identical indentation and physical adjacency.
use super::*;
const TEXT: &str =
    "\u{feff}// boring:reason[24] Sort\r\n// boring:reason[26] API\r\ncall()\r\nother()";
const COMMENTS: [usize; 2] = [1, 2];
#[test]
fn accepts_a_bom_and_crlf_without_extending_the_range() {
    let reasons = LineReasons::new(TEXT, COMMENTS.into_iter());
    assert!(reasons.contains(3, 24));
    assert!(reasons.contains(3, 26));
    assert!(!reasons.contains(4, 24));
    assert!(!reasons.contains(2, 24));
}
proptest::proptest! {
    #[test]
    fn duplicate_reason_runs_bind_only_the_following_line(length in 1..150usize, indent in "[ \t]{0,8}"){
        let note=format!("{indent}# boring:reason[24] retained for replay\n");
        let text=format!("{}{indent}work()\n{indent}next()",note.repeat(length));
        let reasons=LineReasons::new(&text,1..=length);
        assert_eq!(reasons.sites.len(),1);
        assert!(reasons.contains(length+1,24));
        assert!(!reasons.contains(length+2,24));
    }
}
