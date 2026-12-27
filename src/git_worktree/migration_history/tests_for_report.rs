//! Evidence refers to the exact selected revision.
use super::{MigrationHistoryReview, Path};
const PATH: &str = "migrations/m.sql";
const MESSAGE: &str = "deleted";
#[test]
fn no_commit_is_invented() {
    let review = {
        // Record the message before any baseline has been selected.
        let mut review = MigrationHistoryReview::default();
        review.report(Path::new(PATH), MESSAGE);
        review
        // boring:reason[51] Only the operation under test mutates the review. Assertions inspect the finished result.
    };
    assert_eq!(review.findings[0].cause, MESSAGE);
}
proptest::proptest! {
    #[test]
    fn attach_pinned_revision(id in "[a-f0-9]{40}"){
        let mut review=MigrationHistoryReview{baseline:Some(id.clone()),..Default::default()};
        review.report(Path::new(PATH),MESSAGE);
        let cause=&review.findings[0].cause;
        proptest::prop_assert_eq!(cause,&format!("deleted Baseline {id}."));
    }
}
