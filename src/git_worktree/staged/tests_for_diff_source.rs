//! Conflict status takes precedence over the destination mode for selected sources.
use super::diff_source;
const CONFLICT: &[u8] = b":000000 000000 0 0 U";
const SOURCE: &str = "query.sql";
#[test]
fn unresolved_source_blocks_a_full_scan() {
    assert!(diff_source(CONFLICT, SOURCE.into(), None).is_err());
}
proptest::proptest! {
    #[test]
    fn filtered_conflict_is_scoped_to_its_path(name in "[a-z]{1,12}", selected in proptest::bool::ANY){
        let file=std::path::PathBuf::from(format!("{name}.py"));
        let paths=selected.then(||file.clone()).into_iter().collect();
        proptest::prop_assert_eq!(diff_source(CONFLICT,file,Some(&paths)).is_err(),selected);
    }
}
