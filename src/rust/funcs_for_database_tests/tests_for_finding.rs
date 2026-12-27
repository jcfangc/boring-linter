//! File-level findings keep the owner and stable rule identity.
use super::finding;
use std::path::Path;
const FILE: &str = "migrations/1.sql";
const HISTORY: u16 = 63;
#[test]
fn history_has_its_own_code() {
    let result = finding(HISTORY, Path::new(FILE), String::new());
    assert_eq!(result.rule, "DATABASE_MIGRATION_SUITE");
    assert_eq!(result.line, 1);
}
proptest::proptest! {
    #[test]
    fn retains_the_original_cause_and_path(rule in 61u16..=63,name in "[a-z]+",cause in ".{0,70}") {
        let path=Path::new(&name);
        let result=finding(rule,path,cause.clone());
        assert_eq!(result.path,path);
        assert_eq!(result.cause,cause);
        assert_eq!(result.rule,["DATABASE_OPERATION_TEST","DATABASE_MIGRATION_TEST","DATABASE_MIGRATION_SUITE"][usize::from(rule-61)]);
    }
}
