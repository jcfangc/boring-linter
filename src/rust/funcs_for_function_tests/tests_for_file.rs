//! Snapshot boundaries precede filesystem access, including duplicate visits.
use super::{Review, Worktree, test_support_for_review::tree};
use std::path::Path;
const SOURCE: &str = "lib.rs";
const DIR: &str = "";
#[test]
fn excluded_file_is_not_opened() {
    let snapshot = tree();
    let mut review = Review::fixture(&snapshot);
    review
        .file(Path::new(SOURCE), Path::new(DIR), true)
        .unwrap();
    assert!(review.seen.is_empty());
    // boring:reason[51] Check that visiting a missing file did not create a route.
}
proptest::proptest! {
    #[test]
    fn repeated_identical_routes_are_idempotent(repeats in 1..7usize, wired in proptest::bool::ANY) {
        let root=tempfile::tempdir().unwrap();
        std::fs::write(root.path().join(SOURCE),"fn f() {}").unwrap();
        let snapshot=Worktree{root:root.path().into(),sources:[SOURCE.into()].into()};
        let mut review=Review::fixture(&snapshot);
        for _ in 0..repeats {review.file(Path::new(SOURCE),Path::new(DIR),wired).unwrap();}
        assert_eq!(review.findings.len(),2);
        assert_eq!(review.seen.len(),1);
    }
}
