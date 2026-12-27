//! Preserve input order and distinguish paths that happen to share a spelling.
use super::{Exemption, ExemptionScope, parse_exemptions, test_support_for_exemption::entry};
const RULE: u16 = 22;
const OWNER: &str = "src";
#[test]
fn a_file_and_directory_are_distinct_decisions() {
    let file = Exemption {
        scope: ExemptionScope::File(OWNER.into()),
        ..entry(RULE)
    };
    let directory = Exemption {
        scope: ExemptionScope::Directory(OWNER.into()),
        ..entry(RULE)
    };
    let bytes = serde_json::to_vec(&[file, directory]).unwrap();
    let rows = parse_exemptions(bytes.as_slice()).unwrap();
    assert_eq!(serde_json::to_vec(&rows).unwrap(), bytes);
}
proptest::proptest! {
    #[test]
    fn nonadjacent_duplicate_is_rejected(gap in 1..30u16,repeat in proptest::bool::ANY){
        let mut rows=(1..=gap).map(entry).collect::<Vec<_>>();
        rows.push(entry(if repeat {1}else{gap+1}));
        let bytes=serde_json::to_vec(&rows).unwrap();
        proptest::prop_assert_eq!(parse_exemptions(bytes.as_slice()).is_err(),repeat);
    }
}
