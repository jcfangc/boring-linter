use super::{test_support_for_worktree::*, *};
const INPUT: &str = "other.rs";
#[test]
fn outside_files_are_not_selectable() {
    let temp = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let path = write(outside.path(), INPUT);
    assert!(relative_selectors(temp.path(), &[path]).unwrap().is_empty());
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn absolute_names_are_made_relative(name in "[a-z]{1,10}") {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let file = format!("{name}.py");
        let absolute = write(&root,&file);
        let paths = relative_selectors(&root,&[absolute]).unwrap();
        assert!(paths.contains(Path::new(&file)));
    }
}
