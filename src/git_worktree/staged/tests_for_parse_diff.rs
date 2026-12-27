//! NUL pairs preserve unusual paths and reject truncation before reporting.
use super::parse_diff;
const PARTIAL: &[u8] = b":000000 100644 0 1234567890123456789012345678901234567890 A\0x.rs";
#[test]
fn reject_missing_final_terminator() {
    assert!(parse_diff(PARTIAL, None).is_err());
}
proptest::proptest! {
    #[test]
    fn sort_by_full_path_without_splitting_whitespace(name in "[abc \\t\\n]{1,16}"){
        let blob="1".repeat(40);
        let meta=format!(":100644 100755 {blob} {blob} M");
        let text=format!("{meta}\0z{name}.rs\0{meta}\0a{name}.py\0");
        let sources=parse_diff(text.as_bytes(),None).unwrap();
        proptest::prop_assert_eq!(sources.len(),2);
        proptest::prop_assert_eq!(sources[0].path.to_str().unwrap(),format!("a{name}.py"));
        proptest::prop_assert_eq!(sources[1].path.to_str().unwrap(),format!("z{name}.rs"));
    }
}
