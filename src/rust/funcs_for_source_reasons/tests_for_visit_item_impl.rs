use super::test_support_for_review_source::count;
use super::*;
#[test]
fn trait_signature_is_not_repeated() {
    assert_eq!(
        count(
            "impl T for A {fn take(self, x: String) {fn nested(x: String) {}}}",
            BORROW_PARAMETER
        ),
        1
    );
}
proptest::proptest! {
    #[test]
    fn inherent_signatures_are_owned_locally(trait_impl in proptest::bool::ANY){
        let header=if trait_impl{"impl T for A"}else{"impl A"};
        assert_eq!(count(&format!("{header} {{fn consume(self){{}}}}"),BORROW_PARAMETER),usize::from(!trait_impl));
    }
}
