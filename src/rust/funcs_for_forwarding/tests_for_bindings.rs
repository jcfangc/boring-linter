use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str = "fn send((a,b):(u8,u8))->u8{push(a,b)}";
const EXPECTED: &[Site] = &[];

#[test]
fn destructuring_is_work() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn mutable_identifier_is_still_a_binding(name in "item_[a-z]{1,9}") {
        let source = format!("fn send(mut {name}:u8)->u8{{push({name})}}");
        verify(&source, &[Site::Forward(1)]);
    }
}
