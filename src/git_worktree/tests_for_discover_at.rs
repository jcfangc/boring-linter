use super::{test_support_for_worktree::*, *};
const INPUT: &str = "input.rs";
#[test]
fn empty_selection_is_not_full_scan() {
    let temp = repo();
    write(temp.path(), INPUT);
    assert!(
        Worktree::discover_at(temp.path().into(), Some(&[]))
            .unwrap()
            .sources
            .is_empty()
    );
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn duplicate_selections_collapse(name in "[a-z]{1,12}") {
        let temp = repo();
        let path = write(temp.path(),&format!("{name}.py"));
        let selected = [path.clone(),path];
        let tree = Worktree::discover_at(temp.path().into(),Some(&selected)).unwrap();
        assert_eq!(tree.sources.len(),1);
    }
}
