use super::{test_support_for_worktree::*, *};
const BLOCK: &str = "blocked";
#[test]
fn non_directory_ancestor_hides_a_file() {
    let temp = tempfile::tempdir().unwrap();
    write(temp.path(), BLOCK);
    assert!(!is_worktree_file(temp.path(), Path::new("blocked/main.rs")).unwrap());
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn only_leaf_files_are_sources(name in "[a-z]{1,10}") {
        let temp = tempfile::tempdir().unwrap();
        let file = format!("{name}/main.rs");
        write(temp.path(),&file);
        assert!(!is_worktree_file(temp.path(),Path::new(&name)).unwrap());
        assert!(is_worktree_file(temp.path(),Path::new(&file)).unwrap());
    }
}
