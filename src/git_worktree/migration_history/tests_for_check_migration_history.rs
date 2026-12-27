//! A bad explicit revision must fail before applicability is considered.
use super::{Path, check_migration_history};
const ROOT: &str = ".";
const MISSING: &str = "refs/heads/invalid..revision";
#[test]
fn bad_revision_is_not_an_empty_review() {
    assert!(
        check_migration_history(Path::new(ROOT), &[], false, Some(MISSING), false, &[]).is_err()
    );
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn invalid_revision_blocks_both_modes(staged in proptest::bool::ANY,explicit in proptest::bool::ANY,name in "[a-z]{1,8}"){
        let revision=format!("refs/heads/{name}..bad");
        let result=check_migration_history(Path::new(ROOT),&[],staged,Some(&revision),explicit,&[]);
        proptest::prop_assert!(result.is_err());
    }
}
