//! Only whitespace outside lexical comment tokens contributes layout.
use super::trivia_has_blank_line;
#[test]
fn blank_inside_nested_comment_is_not_a_boundary() {
    assert!(!trivia_has_blank_line("\n/* doc /* inner\n\n*/ end */\n"));
    assert!(trivia_has_blank_line("// text\r\n \r\n"));
}
proptest::proptest! {
    #[test]
    fn exterior_line_breaks_are_counted_independently(n in 0..8usize, internal in 0..8usize){
        let text=format!("/*{}*/{}// note\n","\n".repeat(internal),"\n".repeat(n));
        proptest::prop_assert_eq!(trivia_has_blank_line(&text),n>=2);
    }
}
