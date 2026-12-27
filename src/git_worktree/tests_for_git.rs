use super::{test_support_for_worktree::*, *};

#[test]
fn missing_repository_is_an_error() {
    let temp = tempfile::tempdir().unwrap();
    assert!(git(temp.path(), &["rev-parse", "--git-dir"], &[]).is_err());
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn brackets_are_literal(name in "[a-z]{1,8}") {
        let temp = repo();
        let root = temp.path();
        let file = format!("[{name}].rs");
        write(root,&file);
        write(root,"a.rs");
        stage(root);
        assert_eq!(git(root,&["ls-files","-z"],&[Path::new(&file)]).unwrap(),format!("{file}\0").as_bytes());
    }
}
