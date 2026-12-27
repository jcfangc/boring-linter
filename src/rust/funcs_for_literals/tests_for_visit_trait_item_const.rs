use super::test_support_for_review_literals::verify;
const SOURCE: &str = "trait T {const N:u8=3;}";
const EXPECTED: &[usize] = &[];
#[test]
fn default_constant_is_named() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn default_method_still_checked(name in "item_[a-z]{1,8}") {
        let source = format!("trait T {{const {name}:&str=\"{name}\";\nfn f(){{\"{name}\";}}}}");
        verify(&source, &[2]);
    }
}
