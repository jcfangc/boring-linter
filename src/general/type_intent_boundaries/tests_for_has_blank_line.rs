use super::has_blank_line;
#[test]
fn ignores_partial_edges() {
    assert!(!has_blank_line("   \n   "));
    assert!(has_blank_line("left\r\n \t\r\nright"));
}
proptest::proptest! {
    #[test]
    fn only_complete_empty_lines_count(content in "[a-z]{0,10}") {
        let gap = format!("a\n {content} \nb");
        assert_eq!(has_blank_line(&gap), content.is_empty());
    }
}
