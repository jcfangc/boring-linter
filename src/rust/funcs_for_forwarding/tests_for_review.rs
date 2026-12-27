use crate::rust::funcs_for_thin_wrappers::test_support_for_review_thin_wrappers::{Site, verify};
const SOURCE: &str =
    "// boring:reason[68] Preserve a compatibility export.\n#[inline]\nfn send(v:u8)->u8{push(v)}";
const EXPECTED: &[Site] = &[];

#[test]
fn attribute_reason() {
    verify(SOURCE, EXPECTED);
}
proptest::proptest! {
    #[test]
    fn reason_on_signature(name in "item_[a-z]{1,9}") {
        let source = format!("#[inline]\n// boring:reason[68] Preserve {name} as a public alias.\nfn {name}(v:u8)->u8{{push(v)}}");
        verify(&source, &[]);
    }
}
