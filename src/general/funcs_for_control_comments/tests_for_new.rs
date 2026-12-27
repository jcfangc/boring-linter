use super::*;
#[test]
fn trailing_comment_does_not_enter_the_index() {
    assert!(
        ControlComments::new("use_it() # trailing", std::iter::once((1, "# trailing")))
            .comments
            .is_empty()
    );
}
proptest::proptest! {
    #[test]
    fn leading_whitespace_is_preserved(width in 0usize..24) {
        let prefix = " ".repeat(width);
        let source = format!("{prefix}# prepare");
        let scan = ControlComments::new(&source,std::iter::once((1,"# prepare")));
        assert_eq!(scan.comments[&1],Some(prefix.as_str()));
    }
}
