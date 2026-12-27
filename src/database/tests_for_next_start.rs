use super::*;
const EMPTY_SQL: &str = ";; ; -- nothing";
#[test]
fn delimiters_do_not_invent_statements() {
    let mut parser = Parser::new(&PostgreSqlDialect {})
        .try_with_sql(EMPTY_SQL)
        .unwrap();
    assert!(next_start(&mut parser).is_none());
    // boring:reason[51] The parser cursor is consumed to verify end of input.
}
proptest::proptest! {
    #[test]
    fn empty_statements_preserve_line_numbers(count in 0usize..24) {
        let sql = format!("{}SELECT 1", ";\n".repeat(count));
        let mut parser = Parser::new(&PostgreSqlDialect {}).try_with_sql(&sql).unwrap();
        assert_eq!(next_start(&mut parser).unwrap().line, count as u64 + 1);
        assert_eq!(parse_next(&mut parser).unwrap().to_string(), "SELECT 1");
    }
}
