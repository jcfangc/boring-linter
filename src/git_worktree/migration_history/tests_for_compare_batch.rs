//! Raw bytes must match even when the decoded SQL is equivalent.
use super::{
    Frozen, HashRequest, MigrationHistoryReview, Path, compare_batch,
    test_support_for_check_migration_history::{baseline_with_file, repository},
    tree_entries,
};
const HEAD: &str = "HEAD";
const FIRST: &str = "migrations/initial.sql";
const CRLF: &str = "SELECT 1;\r\n";

#[test]
fn line_ending_change_is_visible() {
    let baseline = baseline_with_file();
    let temp = baseline.temp;
    let root = temp.path();
    let entries = tree_entries(root, HEAD).unwrap();
    let path = Path::new(FIRST);
    let migration = Frozen {
        path,
        expected: &entries[path],
    };
    let request = HashRequest {
        migration: &migration,
        full_path: root.join(path),
    };
    // Replace the final LF with CRLF on the original file without reopening its path.
    let file = baseline.file;
    std::io::Seek::rewind(&mut &file).unwrap();
    std::io::Write::write_all(&mut &file, CRLF.as_bytes()).unwrap();
    let review = {
        // Compare the CRLF bytes against the original LF blob.
        let mut review = MigrationHistoryReview::default();
        compare_batch(root, &[request], &mut review).unwrap();
        review
        // boring:reason[51] Only the operation under test mutates the review. Assertions inspect the finished result.
    };
    assert_eq!(review.diagnostics().count(), 1);
}
proptest::proptest! {
    #![proptest_config(proptest::test_runner::Config::with_cases(4))]
    #[test]
    fn identical_repeated_inputs_have_one_hash_each(count in 1..9usize){
        let temp=repository();
        let root=temp.path();
        let entries=tree_entries(root,HEAD).unwrap();
        let path=Path::new(FIRST);
        let migration=Frozen{path,expected:&entries[path]};
        let batch=(0..count).map(|_|HashRequest{migration:&migration,full_path:root.join(path)}).collect::<Vec<_>>();
        let mut review=MigrationHistoryReview::default();
        compare_batch(root,&batch,&mut review).unwrap();
        proptest::prop_assert!(review.findings.is_empty());
    }
}
