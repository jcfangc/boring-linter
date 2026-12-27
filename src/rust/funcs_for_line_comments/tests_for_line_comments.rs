#[test]
fn ignores_string_contents() {
    assert_eq!(
        super::line_comments("\"// fake\"\n// real\r\n").next(),
        Some((2, "// real"))
    );
}
proptest::proptest! {
    #[test]
    fn preserves_text(body in "[a-z ]{1,20}") {
        let source = format!("//{body}\r\n");
        assert_eq!(super::line_comments(&source).next().unwrap().1, source.trim_end_matches(['\r','\n']));
    }
}
