//! Pinned trees exclude worktree-only changes.
use super::{Path, test_support_for_check_migration_history::repository, tree_entries};
const HEAD: &str = "HEAD";
const FIRST: &str = "migrations/initial.sql";
#[test]
fn deleted_path_remains_in_commit() {
    let temp = repository();
    std::fs::remove_file(temp.path().join(FIRST)).unwrap();
    assert!(
        tree_entries(temp.path(), HEAD)
            .unwrap()
            .contains_key(Path::new(FIRST))
    );
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(4))]
    #[test]
    fn worktree_edits_do_not_change_a_tree_id(bytes in proptest::collection::vec(proptest::num::u8::ANY,0..64)){
        let temp=repository();
        let before=tree_entries(temp.path(),HEAD).unwrap();
        std::fs::write(temp.path().join(FIRST),bytes).unwrap();
        proptest::prop_assert_eq!(tree_entries(temp.path(),HEAD).unwrap(),before);
    }
}
