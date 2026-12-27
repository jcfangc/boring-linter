//! Build independent operation evidence without consulting a filesystem.
use super::*;
/// A query whose actual source differs from the declared directory.
pub(super) struct Example {
    pub(super) sql_path: &'static str,
    pub(super) rust_path: &'static str,
    pub(super) declared: &'static str,
    pub(super) observed: &'static str,
    pub(super) first_line: usize,
    pub(super) second_line: usize,
    pub(super) statement: &'static str,
}
impl Default for Example {
    fn default() -> Self {
        const QUERY: &str = "src/databases/query/apples/read.sql";
        const INLINE: &str = "src/databases/query/apples/read.rs";
        const TABLE: &str = "apples";
        const OTHER: &str = "orders";
        const FIRST: usize = 1;
        const SECOND: usize = 2;
        const SQL: &str = "SELECT * FROM orders";
        Self {
            sql_path: QUERY,
            rust_path: INLINE,
            declared: TABLE,
            observed: OTHER,
            first_line: FIRST,
            second_line: SECOND,
            statement: SQL,
        }
    }
}
pub(super) fn witness(line: usize, explained: bool) -> EvidenceSite<'static> {
    EvidenceSite {
        line,
        explained,
        path: Path::new(Example::default().sql_path),
    }
}
pub(super) fn read(name: &str) -> Relations {
    Relations {
        names: [name.to_owned()].into(),
        ..Relations::default()
    }
}
pub(super) fn statement() -> Statement {
    sqlparser::parser::Parser::parse_sql(
        &sqlparser::dialect::PostgreSqlDialect {},
        Example::default().statement,
    )
    .unwrap()
    .pop()
    .unwrap()
}
