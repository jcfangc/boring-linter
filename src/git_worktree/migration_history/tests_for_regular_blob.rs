//! Only resolved regular blobs supply comparable content.
use super::regular_blob;
#[test]
fn malformed_regular_ids_fail_but_symlinks_are_excluded() {
    assert!(regular_blob(b"100644 blob short", false).is_err());
    assert_eq!(regular_blob(b"120000 blob link", false).unwrap(), None);
}
proptest::proptest! {
    #[test]
    fn only_stage_zero_can_match(stage in 0..4u8, id in "[0-9a-f]{40}|[0-9a-f]{64}"){
        let text=format!("100755 {id} {stage}");
        proptest::prop_assert_eq!(regular_blob(text.as_bytes(),true).unwrap(),(stage==0).then_some(id.as_str()));
    }
}
