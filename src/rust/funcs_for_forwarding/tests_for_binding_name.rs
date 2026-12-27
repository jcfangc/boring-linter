use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str = "fn send(a:u8)->u8{push(global::a)}";
const EXPECTED: &[Site] = &[];

#[test]
fn qualified_argument_is_not_local() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn raw_and_plain_are_same_name(name in "item_[a-z]{1,9}") {
        let source = format!("fn send(r#{name}:u8)->u8{{push({name})}}");
        verify(&source, &[Site::Forward(1)]);
    }
}
