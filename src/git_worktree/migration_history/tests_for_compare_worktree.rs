//! Files must be both present and tracked before comparing bytes.
use super::{
    Entries, Frozen, MigrationHistoryReview, Path, compare_worktree,
    test_support_for_check_migration_history::repository, tree_entries,
};
const HEAD: &str = "HEAD";
const FIRST: &str = "migrations/initial.sql";
#[test]
fn an_untracked_copy_cannot_restore_history() {
    let temp = repository();
    let root = temp.path();
    let entries = tree_entries(root, HEAD).unwrap();
    let path = Path::new(FIRST);
    let migration = Frozen {
        path,
        expected: &entries[path],
    };
    let review = {
        // Leave the working file intact while simulating its removal from the index.
        let mut review = MigrationHistoryReview::default();
        compare_worktree(root, root, &[migration], &Entries::new(), &mut review).unwrap();
        review
        // boring:reason[51] Only the operation under test mutates the review. Assertions inspect the finished result.
    };
    assert_eq!(review.diagnostics().count(), 1);
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(4))]
    #[test]
    fn missing_files_each_have_one_finding(count in 1..15usize){
        let temp=repository();
        let root=temp.path();
        let paths=(0..count).map(|n|root.join(format!("{n}.sql"))).collect::<Vec<_>>();
        let frozen=paths.iter().map(|path|Frozen{path,expected:"absent"}).collect::<Vec<_>>();
        let mut review=MigrationHistoryReview::default();
        compare_worktree(root,root,&frozen,&Entries::new(),&mut review).unwrap();
        proptest::prop_assert_eq!(review.diagnostics().count(),count);
    }
}
