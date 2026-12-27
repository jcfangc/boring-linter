//! Clap splits lists before checking individual identifier tokens.
use super::*;
#[test]
fn rejects_empty_and_unsplit_lists() {
    assert!(parse_comment_keyword("").is_err());
    assert!(parse_comment_keyword("fn,struct").is_err());
    assert_eq!(parse_comment_keyword("_T2").unwrap(), "_T2");
}
proptest::proptest! {
    #[test]
    fn rejects_numeric_prefix_but_keeps_internal_digits(token in "[a-zA-Z_][a-zA-Z_0-9]{0,40}", digit in 0..10u8){
        assert!(parse_comment_keyword(&format!("{digit}{token}")).is_err());
        assert_eq!(parse_comment_keyword(&token).unwrap(),token);
    }
}
