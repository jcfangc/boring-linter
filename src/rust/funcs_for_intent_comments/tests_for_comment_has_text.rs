//! A trailing comment cannot satisfy a later sibling.
use super::comment_has_text;
#[test]
fn a_new_line_must_start_outside_the_comment() {
    assert!(!comment_has_text(
        " /* trailing\n body */ /* same line */\n",
        false
    ));
    assert!(comment_has_text(" /* trailing */\n // next step\n", false));
}
proptest::proptest! {
    #[test]
    fn nested_delimiters_remain_one_comment(depth in 1..24usize,first in proptest::bool::ANY){
        let comment=format!("{}calculate tax{}","/*".repeat(depth),"*/".repeat(depth));
        proptest::prop_assert_eq!(comment_has_text(&comment,first),first);
        proptest::prop_assert!(comment_has_text(&("\n".to_owned()+&comment),false));
    }
}
