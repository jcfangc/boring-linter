//! Only full ASCII Git object IDs can identify frozen content.
use super::valid_object_id;
#[test]
fn reject_abbreviations_and_non_hex_digits() {
    assert!(!valid_object_id("deadbeef"));
    assert!(!valid_object_id(&"g".repeat(40)));
}
proptest::proptest! {
    #[test]
    fn only_supported_widths_pass(width in 0..90usize){
        proptest::prop_assert_eq!(valid_object_id(&"a".repeat(width)),matches!(width,40|64));
    }
}
