use super::test_support_for_worktree::child;
const NESTED: &str = "sub/path";
#[test]
fn root_from_nested_caller() {
    child(NESTED, false);
}

proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn root_is_independent_of_child_name(name in "dir [a-z]{1,8}") {
        child(&name,false);
    }
}
