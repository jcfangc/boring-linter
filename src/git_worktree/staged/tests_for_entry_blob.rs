//! Only a single record at the exact selected path can supply policy bytes.
use super::{Path, entry_blob};
const NAME: &str = "config";
const RECORD: &[u8] = b"100644 1234567890123456789012345678901234567890 0\tconfig/item\0";
#[test]
fn reject_a_single_descendant_returned_for_a_directory() {
    assert!(entry_blob(RECORD, Path::new(NAME)).is_err());
}
proptest::proptest! {
    #[test]
    fn stage_zero_is_required_even_for_one_record(stage in 0u8..4, name in "[abc \\t\\n]{1,16}"){
        let blob="1".repeat(64);
        let entry=format!("100755 {blob} {stage}\t{name}\0");
        let result=entry_blob(entry.as_bytes(),Path::new(&name));
        proptest::prop_assert_eq!(result.ok(),(stage==0).then_some(blob.as_str()));
    }
}
