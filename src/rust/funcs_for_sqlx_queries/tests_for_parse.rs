//! Parse errors are relevant only when the source can mention SQLx.
use super::Scan;
const BROKEN: &str = "fn broken(sqlx::";
#[test]
fn candidate_syntax_errors_reach_the_caller() {
    assert!(Scan::parse(BROKEN).is_err());
}
proptest::proptest! {
    #[test]
    fn an_unrelated_source_needs_no_syntax_walk(prefix in "[a-c]+") {
        let scan=Scan::parse(&format!("{prefix}(")).unwrap();
        assert!(scan.sites.is_empty());
        assert!(!scan.sources.used);
    }
}
