use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str = "trait Api {fn run(&self);}";
const EXPECTED: &[Site] = &[];

#[test]
fn required_method() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn default_method(name in "item_[a-z]{1,9}") {
        let source = format!("trait Api{{fn {name}(&self)->u8{{self.send()}}}}");
        verify(&source, &[Site::Forward(1)]);
    }
}
