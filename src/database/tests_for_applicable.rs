use super::DatabaseSources;
#[test]
fn ordinary_sql_is_insufficient_for_business_checks() {
    let sources = DatabaseSources {
        sql: true,
        ..Default::default()
    };
    assert_eq!(sources.applicable(58), Some(true));
    assert_eq!(sources.applicable(84), Some(false));
    assert_eq!(sources.applicable(92), Some(false));
}
proptest::proptest! {
    #[test]
    fn foreign_rules_remain_unclassified(number in 1000u16..u16::MAX, sql in proptest::bool::ANY) {
        let sources = DatabaseSources { sql, ..Default::default() };
        assert_eq!(sources.applicable(number), None);
    }
}
