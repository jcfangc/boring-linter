use super::{test_support_for_worktree::*, *};
const INPUT: &str = "tests/projects/tool.sh";
#[test]
fn exclude_nested_tracked_fixture() {
    let temp = repo();
    write(temp.path(), INPUT);
    stage(temp.path());
    assert!(
        tracked_outside(temp.path(), &["tests/projects".into()])
            .unwrap()
            .is_empty()
    );
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn similarly_named_tracked_files_remain(name in "[a-z]{1,10}") {
        let temp = repo();
        let file = format!("{name}.sh");
        write(temp.path(),&file);
        stage(temp.path());
        assert!(tracked_outside(temp.path(),&[name.into()]).unwrap().contains(Path::new(&file)));
    }
}
