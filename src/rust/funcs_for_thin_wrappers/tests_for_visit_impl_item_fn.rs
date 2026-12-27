use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str = "impl Foo{fn run(&self){self.send(self)}}";
const EXPECTED: &[Site] = &[];

#[test]
fn receiver_also_passed_twice() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn receiver_consumed_once(name in "item_[a-z]{1,9}") {
        let source = format!("impl Foo{{fn {name}(&self,a:u8)->u8{{self.send(a)}}}}");
        verify(&source, &[Site::Forward(1)]);
    }
}
