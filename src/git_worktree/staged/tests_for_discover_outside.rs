//! Skip only the named subtree.
use super::test_support_for_staged_files::{Operation, exercise};
const COUNT: usize = 1;
#[test]
fn skip_only_the_named_subtree() {
    exercise(Operation::Outside, COUNT);
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn duplicate_skip_paths_are_idempotent(count in 0..12usize){
        exercise(Operation::Outside,count);
    }
}
