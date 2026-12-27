use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str = "struct Unit;";
const EXPECTED: &[Site] = &[];

#[test]
fn unit_not_newtype() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn one_visible_field(name in "item_[a-z]{1,9}") {
        let source = format!("struct Entry{{{name}:u8}}");
        verify(&source, &[Site::Field(1)]);
    }
}
