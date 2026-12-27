use super::{test_support_for_effect::parse, *};
#[test]
fn planning_is_neutral_and_execution_is_not() {
    assert!(matches!(
        effect(&parse("EXPLAIN DELETE FROM apples")),
        Effect::Neutral
    ));
    assert!(matches!(
        effect(&parse("EXPLAIN ANALYZE DELETE FROM apples")),
        Effect::Write("DELETE")
    ));
    assert!(matches!(
        effect(&parse("EXPLAIN (ANALYZE 'o') SELECT 1")),
        Effect::Unknown
    ));
}
proptest::proptest! {
    #[test]
    fn copy_query_inherits_nested_write(table in "t_[a-z]{1,9}") {
        let sql = format!("COPY (WITH saved AS (INSERT INTO {table} VALUES(1) RETURNING *) SELECT * FROM saved) TO STDOUT");
        assert!(matches!(effect(&parse(&sql)), Effect::Write("INSERT")));
    }
}
