use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str = "fn outer(){fn send(a:u8)->u8{push(a)} }";
const EXPECTED: &[Site] = &[Site::Forward(1)];

#[test]
fn nested_item() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn async_forward(name in "item_[a-z]{1,9}") {
        let source = format!("async fn {name}(a:u8)->u8{{send(a).await}}");
        verify(&source, &[Site::Forward(1)]);
    }
}
