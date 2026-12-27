use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str =
    "// boring:reason[69] Keep quantities distinct.\n#[derive(Clone)]\nstruct Amount(u8);";
const EXPECTED: &[Site] = &[];

#[test]
fn reason_on_attribute() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn other_rule_does_not_authorize(name in "item_[a-z]{1,9}") {
        let source = format!("// boring:reason[68] Retain a stable function name.\nstruct Amount {{ {name}:u8 }}");
        verify(&source, &[Site::Field(2)]);
    }
}
