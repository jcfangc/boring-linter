use super::{test_support_for_effect::parse, *};
#[test]
fn duplicate_flags_leave_execution_unknown() {
    assert!(matches!(
        effect(&parse("EXPLAIN (ANALYZE TRUE, ANALYZE FALSE) SELECT 1")),
        Effect::Unknown
    ));
    assert_eq!(executes_explain(true, &[]), Some(true));
}
proptest::proptest! {
    #[test]
    fn unrelated_options_preserve_execution(enabled in proptest::bool::ANY, verbose in proptest::bool::ANY) {
        let sql = format!("EXPLAIN (VERBOSE {verbose}, ANALYZE {enabled}) SELECT 1");
        let result = effect(&parse(&sql));
        assert_eq!(matches!(result,Effect::Read), enabled);
        assert_eq!(matches!(result,Effect::Neutral), !enabled);
    }
}
