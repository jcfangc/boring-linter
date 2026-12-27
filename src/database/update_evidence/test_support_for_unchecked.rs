//! Parse a single assignment fixture and expose the two distinct update findings.
use super::*;
use sqlparser::{ast::Statement, dialect::PostgreSqlDialect, parser::Parser};

pub(super) fn update(sql: &str) -> Update {
    let stmt = crate::database::parse_next(
        &mut Parser::new(&PostgreSqlDialect {})
            .try_with_sql(sql)
            .unwrap(),
    )
    .unwrap();
    // Every fixture in this suite must exercise the UPDATE path.
    let Statement::Update(update) = stmt else {
        // A different statement would make absence assertions vacuous.
        panic!("expected UPDATE in {sql}");
    };
    update
}

pub(super) fn check(sql: &str, parameters: &[&str], calculations: &[&str]) {
    let result = unchecked(&update(sql), true);
    assert_eq!(result.parameters, parameters, "{sql}");
    assert_eq!(result.calculations, calculations, "{sql}");
}
