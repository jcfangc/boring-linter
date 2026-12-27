//! Diagnostics retain every recorded path in order.
use super::{MigrationHistoryReview, Path};
#[test]
fn empty_review_has_no_placeholder() {
    assert_eq!(MigrationHistoryReview::default().diagnostics().count(), 0);
}
proptest::proptest! {
    #[test]
    fn findings_keep_order_and_rule(names in proptest::collection::vec("m[a-z]{1,6}",0..16)){
        let mut review=MigrationHistoryReview::default();
        for name in &names {review.report(Path::new(name),"changed");}
        let rows=review.diagnostics().collect::<Vec<_>>();
        proptest::prop_assert_eq!(rows.len(),names.len());
        for (row,name) in rows.iter().zip(&names){
            proptest::prop_assert_eq!(row.path,Path::new(name));
            proptest::prop_assert_eq!(row.rule,"MIGRATION_HISTORY_IMMUTABILITY");
        }
    }
}
