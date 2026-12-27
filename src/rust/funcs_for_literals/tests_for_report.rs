use super::review_literals;
use std::path::Path;
const FILE: &str = "input.rs";
const SOURCE: &str = "fn f(){'x';}";
const CHARACTER: &str = "character";
#[test]
fn identifies_character() {
    let reports = review_literals(Path::new(FILE), SOURCE).unwrap();
    assert!(reports.first().unwrap().cause.contains(CHARACTER));
}
proptest::proptest! {
    #[test]
    fn numeric_reports_follow_source_lines(offset in 0usize..64, value in 0u32..=u32::MAX) {
        let source = format!("fn f() {{{}{value};}}", "\n".repeat(offset));
        let reports = review_literals(Path::new(FILE), &source).unwrap();
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].line, offset + 1);
        assert!(reports[0].cause.contains("numeric"));
    }
}
