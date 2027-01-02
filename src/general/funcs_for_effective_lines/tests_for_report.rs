use super::*;
const FILE: &str = "table.rs";
#[test]
fn approved_source_has_no_warning_even_above_upper_boundary() {
    let counter = Counter {
        approved: true,
        total: FILE_SPLIT_LIMIT + ONE_LINE,
        ..Default::default()
    };
    assert!(counter.report(Path::new(FILE), FILE).is_empty());
}
proptest::proptest! {
    #[test]
    fn the_upper_tier_always_replaces_the_lower_tier(total in 0usize..900) {
        let counter=Counter{total,..Default::default()};
        let rows=counter.report(Path::new(FILE),FILE);
        assert_eq!(rows.len(),usize::from(total>FILE_REVIEW_LIMIT));
        assert_eq!(rows.first().is_some_and(|r|r.remedy==FILE_SPLIT_ACTION),total>FILE_SPLIT_LIMIT);
    }
}
