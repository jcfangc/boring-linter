use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str = "fn send(a:u8,b:u8)->u8{push(b,a)}";
const EXPECTED: &[Site] = &[Site::Forward(1)];

#[test]
fn reordered_parameters() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn duplicates_do_not_forward_every_argument(name in "item_[a-z]{1,9}") {
        let source = format!("fn send({name}:u8,b:u8)->u8{{push({name},{name})}}");
        verify(&source, &[]);
    }
}
