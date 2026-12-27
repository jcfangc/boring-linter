//! Non-Cargo directories must stay untouched, even with migration-like files.
use super::*;
#[test]
fn empty_project_gets_no_runner() {
    let root = tempfile::tempdir().unwrap();
    let tree = Worktree {
        root: root.path().into(),
        sources: Default::default(),
    };
    assert!(!install_runner(&tree).unwrap());
    assert!(fs::read_dir(root.path()).unwrap().next().is_none());
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(8))]
    #[test]
    fn sql_files_are_not_dependency_evidence(name in "[a-z]{1,10}"){
        let root=tempfile::tempdir().unwrap();
        let file=format!("{name}.sql");
        fs::write(root.path().join(&file),"SELECT 1;").unwrap();
        let tree=Worktree{root:root.path().into(),sources:[file.into()].into()};
        assert!(!install_runner(&tree).unwrap());
        assert!(!root.path().join(".cargo").exists());
        assert!(!root.path().join("scripts").exists());
    }
}
