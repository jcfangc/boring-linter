//! Run the actual PostgreSQL parser before checking extracted names.
use super::*;
use sqlparser::{dialect::PostgreSqlDialect, parser::Parser};
// boring:reason[50] Copy the operation selector into the production collector.
pub(super) fn inspect(kind: OperationKind, sql: &str) -> Relations {
    let statement = crate::database::parse_next(
        &mut Parser::new(&PostgreSqlDialect {})
            .try_with_sql(sql)
            .unwrap(),
    )
    .unwrap();
    collect(kind, &statement)
}
pub(in crate::database::relation_signature) fn verify(
    // boring:reason[50] OperationKind is a Copy selector for the fixture direction.
    kind: OperationKind,
    sql: &str,
    expected: &[&str],
) {
    let result = inspect(kind, sql);
    assert!(!result.incomplete, "{sql}");
    assert!(result.unrepresentable.is_empty(), "{sql}");
    assert!(
        result
            .names
            .iter()
            .map(String::as_str)
            .eq(expected.iter().copied()),
        "{sql}: {:?}",
        result.names
    );
}
