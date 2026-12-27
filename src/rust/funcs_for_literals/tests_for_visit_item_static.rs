use super::test_support_for_review_literals::verify;
const SOURCE: &str = "static N:i32=42;";
const EXPECTED: &[usize] = &[];
#[test]
fn static_initializer_is_named() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn ordinary_locals_remain_visible(name in "item_[a-z]{1,8}") {
        let source = format!("static {name}:&str=\"{name}\";\nfn f(){{let {name}=\"{name}\";}}");
        verify(&source, &[2]);
    }
}
