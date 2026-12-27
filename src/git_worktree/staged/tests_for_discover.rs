//! Removed worktree path remains selectable.
use super::test_support_for_staged_files::{Operation, exercise};
const COUNT: usize = 1;
#[test]
fn removed_worktree_path_remains_selectable() {
    exercise(Operation::Discover, COUNT);
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn duplicates_never_multiply_staged_sources(count in 0..12usize){
        exercise(Operation::Discover,count);
    }
}
