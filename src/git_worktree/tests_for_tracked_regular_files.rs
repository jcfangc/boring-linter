use super::{test_support_for_worktree::*, *};
const SCRIPT: &str = "tool.sh";
const NEW: &str = "fresh.rs";
#[test]
fn does_not_include_new_untracked_source() {
    let temp = repo();
    write(temp.path(), SCRIPT);
    stage(temp.path());
    write(temp.path(), NEW);
    assert_eq!(
        tracked_regular_files(temp.path()).unwrap(),
        [PathBuf::from(SCRIPT)].into()
    );
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn removed_files_vanish_before_staging_deletion(name in "[a-z]{1,10}") {
        let temp = repo();
        let path = write(temp.path(),&format!("{name}.rs"));
        stage(temp.path());
        fs::remove_file(path).unwrap();
        assert!(tracked_regular_files(temp.path()).unwrap().is_empty());
    }
}
