use super::{test_support_for_worktree::*, *};

#[test]
fn returns_absolute_admin_directory() {
    let temp = repo();
    assert_eq!(
        Worktree::git_dir(temp.path()).unwrap(),
        temp.path().canonicalize().unwrap().join(".git")
    );
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn nested_callers_share_admin_directory(name in "[a-z]{1,10}") {
        let temp = repo();
        let nested = temp.path().join(name);
        fs::create_dir(&nested).unwrap();
        assert_eq!(Worktree::git_dir(&nested).unwrap(),Worktree::git_dir(temp.path()).unwrap());
    }
}
