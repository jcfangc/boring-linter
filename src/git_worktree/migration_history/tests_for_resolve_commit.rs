//! A missing object differs from a broken Git invocation.
use super::{resolve_commit, test_support_for_check_migration_history::repository};
const HEAD: &str = "HEAD";
const ABSENT: &str = "refs/heads/not-here";
#[test]
fn missing_ref_is_not_an_operational_error() {
    let temp = repository();
    assert_eq!(resolve_commit(temp.path(), ABSENT).unwrap(), None);
    assert!(resolve_commit(&temp.path().join(ABSENT), HEAD).is_err());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(5))]
    #[test]
    fn option_like_inputs_cannot_change_git_behavior(name in "--[a-z]{2,12}"){
        let temp=repository();
        proptest::prop_assert_eq!(resolve_commit(temp.path(),&name).unwrap(),None);
    }
}
