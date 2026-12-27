use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str = "fn send(a:u8){push(a);}";
const EXPECTED: &[Site] = &[];

#[test]
fn discarded_call() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn explicit_return(name in "item_[a-z]{1,9}") {
        let source = format!("fn send({name}:u8)->u8{{return push({name});}}");
        verify(&source, &[Site::Forward(1)]);
    }
}
