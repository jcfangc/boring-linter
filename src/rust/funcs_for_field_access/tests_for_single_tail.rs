use super::test_support_for_review_field_access::verify;
const SOURCE: &str = "fn f(){({log();x.a}).b;}";
const EXPECTED: &[usize] = &[];
#[test]
fn side_effect_breaks_transparency() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn unsafe_tail_is_transparent(name in "item_[a-z]{1,8}") {
        let source = format!("fn f(){{(unsafe {{x.{name}}}).b;}}");
        verify(&source, &[1]);
    }
}
