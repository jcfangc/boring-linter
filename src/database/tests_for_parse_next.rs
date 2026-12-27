//! A parsed statement must consume its input without hiding later statements.
use super::*;
const BROKEN: &str = "TABLE apples nonsense; DELETE FROM oranges";
const MULTIPLE: &str = "TABLE apples UNION ALL TABLE pears; TABLE orders";
#[test]
fn table_can_start_a_compound_query() {
    let mut parser = Parser::new(&PostgreSqlDialect {})
        .try_with_sql(MULTIPLE)
        .unwrap();
    let first = parse_next(&mut parser).unwrap();
    assert_eq!(first.to_string(), "TABLE apples UNION ALL TABLE pears");
    assert!(next_start(&mut parser).is_some());
    assert_eq!(parse_next(&mut parser).unwrap().to_string(), "TABLE orders");
    // boring:reason[51] Both queries must be read through the same cursor to prove delimiter handling.
}
#[test]
fn trailing_input_invalidates_a_table_prefix() {
    let mut parser = Parser::new(&PostgreSqlDialect {})
        .try_with_sql(BROKEN)
        .unwrap();
    assert!(parse_next(&mut parser).is_err());
    assert!(next_start(&mut parser).is_some());
    assert!(matches!(parse_next(&mut parser), Ok(Statement::Delete(_))));
    // boring:reason[51] Recovery must resume at the next statement on the failed parser itself.
}
proptest::proptest! {
    #[test]
    fn quoted_semicolon_never_splits_a_table_name(name in "rel_[a-z]{1,10}") {
        let sql = format!("TABLE \"{name};tail\"; SELECT 1");
        let mut parser = Parser::new(&PostgreSqlDialect {}).try_with_sql(&sql).unwrap();
        assert!(matches!(parse_next(&mut parser), Ok(Statement::Query(_))));
        assert!(next_start(&mut parser).is_some());
        assert_eq!(parse_next(&mut parser).unwrap().to_string(), "SELECT 1");
    }
}
