use super::{test_support_for_worktree::*, *};
const INPUT: &str = "project/main.py";
#[test]
fn untracked_sources_are_pruned_by_directory() {
    let temp = repo();
    write(temp.path(), INPUT);
    assert!(
        Worktree::discover_outside(temp.path().into(), None, &["project".into()])
            .unwrap()
            .sources
            .is_empty()
    );
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn explicit_selector_cannot_restore_excluded_input(name in "[a-z]{1,12}") {
        let temp = repo();
        let file = write(temp.path(),&format!("{name}/a.rs"));
        let tree = Worktree::discover_outside(temp.path().into(),Some(&[file]),&[name.into()]).unwrap();
        assert!(tree.sources.is_empty());
    }
}
