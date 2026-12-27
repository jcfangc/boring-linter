//! Unresolved destinations cannot identify staged bytes.
use super::verified_blob;

#[test]
fn reject_all_zero_and_non_ascii_ids() {
    assert!(verified_blob(&"0".repeat(40)).is_err());
    assert!(verified_blob(&"é".repeat(32)).is_err());
}
proptest::proptest! {
    #[test]
    fn nonzero_hex_requires_full_width(size in 0..80usize){
        let id="d".repeat(size);
        proptest::prop_assert_eq!(verified_blob(&id).is_ok(),matches!(size,40|64));
    }
}
