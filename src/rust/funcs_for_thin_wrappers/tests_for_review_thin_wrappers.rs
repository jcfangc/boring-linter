use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str = "struct Value(u8);\nfn send(a:u8)->u8{push(a)}";
const EXPECTED: &[Site] = &[Site::Field(1), Site::Forward(2)];

#[test]
fn combined_order() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn no_diagnostics_for_transformation(name in "item_[a-z]{1,9}") {
        let source = format!("struct Pair(u8,u8); fn send({name}:u8)->u8{{push({name}+1)}}");
        verify(&source, &[]);
    }
}
