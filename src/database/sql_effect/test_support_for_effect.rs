//! Parse each case through the same statement dispatch used in production.
use super::*;
use sqlparser::{dialect::PostgreSqlDialect, parser::Parser};
pub(super) fn parse(sql: &str) -> Statement {
    crate::database::parse_next(
        &mut Parser::new(&PostgreSqlDialect {})
            .try_with_sql(sql)
            .unwrap(),
    )
    .unwrap()
}
