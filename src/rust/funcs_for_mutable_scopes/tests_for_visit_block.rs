const SOURCE: &str = "fn f(){\n{let mut x=1;}\n}";
const EXPECTED_LINES: &[usize] = &[2];
use super::test_support_for_review_mutable_scopes::verify;
#[test]
fn nested_binding_only() {
    verify(SOURCE, EXPECTED_LINES);
}
proptest::proptest! {
    #[test]
    fn visit_block_tracks_generated_names(name in "item_[a-z]{1,8}") {
        let source = format!("fn {name}() {{let mut x=1;\n{{let mut y=2;}}\n}}");
        verify(&source, &[3, 2]);
    }
}
