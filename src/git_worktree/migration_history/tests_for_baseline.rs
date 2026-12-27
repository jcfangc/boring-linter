//! Explicit revisions must resolve even if a local main branch exists.
use super::{baseline, resolve_commit, test_support_for_check_migration_history::repository};
const HEAD: &str = "HEAD";
#[test]
fn local_main_is_used_without_a_remote() {
    let temp = repository();
    let expected = resolve_commit(temp.path(), HEAD).unwrap();
    assert!(expected.is_some());
    assert_eq!(baseline(temp.path(), None).unwrap(), expected);
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(5))]
    #[test]
    fn missing_explicit_ref_never_falls_back(name in "refs/heads/absent[a-z]{1,8}"){
        let temp=repository();
        proptest::prop_assert!(baseline(temp.path(),Some(&name)).is_err());
    }
}
