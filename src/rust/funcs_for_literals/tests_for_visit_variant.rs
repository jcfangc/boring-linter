use super::test_support_for_review_literals::verify;
const SOURCE: &str = "enum X {A=3,\nB([u8;4])}";
const EXPECTED: &[usize] = &[2];
#[test]
fn field_lengths_are_not_discriminants() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn computed_discriminant_has_name(name in "item_[a-z]{1,8}") {
        let source = format!("enum X {{{name}=2+3}}");
        verify(&source, &[]);
    }
}
