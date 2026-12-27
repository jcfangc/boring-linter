use super::test_support_for_review_literals::verify;
const SOURCE: &str = "#[doc=\"hello\"] fn f(){}";
const EXPECTED: &[usize] = &[];
#[test]
fn metadata_is_not_logic() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn metadata_does_not_hide_body(name in "item_[a-z]{1,8}") {
        let source = format!("#[doc=\"{name}\"] fn f(){{\n\"{name}\";}}");
        verify(&source, &[2]);
    }
}
