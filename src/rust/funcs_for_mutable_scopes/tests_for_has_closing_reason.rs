const SOURCE: &str = "fn f(){let mut x=\"// boring:reason[51] text\";\n}";
const EXPECTED_LINES: &[usize] = &[2];
use super::test_support_for_review_mutable_scopes::verify;
#[test]
fn string_cannot_explain_scope() {
    verify(SOURCE, EXPECTED_LINES);
}
proptest::proptest! {
    #[test]
    fn has_closing_reason_tracks_generated_names(name in "item_[a-z]{1,8}") {
        let source = format!("fn {name}() {{let mut x=1;\n// boring:reason[51] writes span the block\n}}");
        verify(&source, &[]);
    }
}
