//! A rule selector must fit the catalog's numeric type and use canonical decimal.
use super::*;
#[test]
fn rejects_empty_invisible_and_unbounded_reasons() {
    assert_eq!(reason_number("// boring:reason[24] 缓存需排序"), Some("24"));
    assert_eq!(reason_number("# boring:reason[25] \u{3164}"), None);
    assert_eq!(reason_number("-- boring:reason[26]"), None);
    assert_eq!(reason_number("// boring:reason[0] Invalid"), None);
    assert_eq!(reason_number("# boring:reason[65536] Invalid"), None);
    assert_eq!(reason_number("# boring:reason[24]No separator"), None);
}
proptest::proptest! {
    #[test]
    fn markers_share_the_same_number_grammar(number in 1..=u16::MAX, marker in proptest::sample::select(&["#","//","--"][..])){
        let valid=format!("{marker} boring:reason[{number}] bounded");
        assert_eq!(reason_number(&valid),Some(number.to_string().as_str()));
        assert!(reason_number(&format!("{marker} boring:reason[0{number}] invalid")).is_none());
        assert!(reason_number(&format!("{marker} boring:reason[+{number}] invalid")).is_none());
    }
}
