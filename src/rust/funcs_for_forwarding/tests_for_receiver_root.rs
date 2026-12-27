use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str = "fn send(a:Items)->u8{a[0].push()}";
const EXPECTED: &[Site] = &[];

#[test]
fn reject_indexing() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn projected_receiver(name in "item_[a-z]{1,9}") {
        let source = format!("fn send({name}:Service)->u8{{({name}.pool).push()}}");
        verify(&source, &[Site::Forward(1)]);
    }
}
