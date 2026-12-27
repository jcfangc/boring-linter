use super::*;
const FILE: &str = "sample.py";
const CONTINUED: &str =
    "# Check availability.\nif ok: use()\nelse \\\n:\n    # Wait for capacity.\n    defer()";
#[test]
fn continued_else_accepts_a_comment_after_its_colon() {
    assert!(
        check_control_comments(Path::new(FILE), CONTINUED)
            .unwrap()
            .is_empty()
    );
}
#[test]
fn parser_error_discards_provisional_findings() {
    assert!(check_control_comments(Path::new(FILE), "if ready: run()\nif :").is_err());
}
proptest::proptest! {
    #[test]
    fn ternary_fallback_has_no_separate_site(name in "item_[a-z]{1,10}") {
        let source = format!("value = {name} if enabled else None");
        let rows = check_control_comments(Path::new(FILE), &source).unwrap();
        assert_eq!(rows.len(),1);
        assert!(rows[0].cause.contains("if condition"));
    }
}
