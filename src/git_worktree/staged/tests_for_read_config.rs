//! A real empty config blob is not absent.
use super::test_support_for_staged_files::{Operation, exercise};
const COUNT: usize = 0;
#[test]
fn a_real_empty_config_blob_is_not_absent() {
    exercise(Operation::Read, COUNT);
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(6))]
    #[test]
    fn read_index_bytes_even_after_worktree_edit(count in 0..12usize){
        exercise(Operation::Read,count);
    }
}
