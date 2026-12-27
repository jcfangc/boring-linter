use super::test_support_for_worktree::child;
const SUBDIR: &str = "source dir";
#[test]
fn relative_selection_from_subdirectory() {
    child(SUBDIR, true);
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn nested_callers_receive_root_relative_paths(name in "src/[a-z]{1,9}") {
        child(&name,true);
    }
}
