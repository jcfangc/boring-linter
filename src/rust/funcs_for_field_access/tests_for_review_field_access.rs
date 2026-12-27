use super::test_support_for_review_field_access::verify;
const SOURCE: &str = "fn f(){\n// boring:reason[78] Inspect public wire format.\nx.a.b;\nx.a.b;}";
const EXPECTED: &[usize] = &[4];
#[test]
fn reason_only_covers_next_access() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn multiline_member_line(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{\nx.a\n.{name};}}");
        verify(&source, &[3]);
    }
}
