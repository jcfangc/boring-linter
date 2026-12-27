#[test]
fn counts_multiline_tokens() {
    const SOURCE: &str = "/*\n*/ // real";
    let comment = super::positioned_comments(SOURCE).next().unwrap();
    assert_eq!(comment.line, 2);
    assert_eq!(comment.offset, 6);
}
proptest::proptest! {
    #[test]
    fn offsets_are_bytes(prefix in "[量a ]{1,20}") {
        let source = format!("{prefix}// real");
        assert_eq!(super::positioned_comments(&source).next().unwrap().offset, prefix.len());
    }
}
