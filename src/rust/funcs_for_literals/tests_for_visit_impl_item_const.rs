use super::test_support_for_review_literals::verify;
const SOURCE: &str = "impl X {const N:u8=2;}";
const EXPECTED: &[usize] = &[];
#[test]
fn inherent_constant_is_named() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn methods_still_checked(name in "item_[a-z]{1,8}") {
        let source = format!("impl X {{const {name}:&str=\"{name}\";\nfn f(){{\"{name}\";}}}}");
        verify(&source, &[2]);
    }
}
