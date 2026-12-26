//! Review explicit materialization of PostgreSQL query results.

use sqlparser::ast::{CteAsMaterialized, Query, Select, Spanned, Statement};
use sqlparser::tokenizer::Location;

use super::{Review, Site};

pub(super) const RULE: u16 = 86;

impl<'a> Review<'a, '_> {
    pub(super) fn table_as(
        &mut self,
        site: &Site<'a, '_>,
        root: Option<Location>,
        statement: &Statement,
    ) {
        // Ordinary tables have no source query. Rule 59 covers materialized views.
        if self.enabled(RULE)
            && let Statement::CreateTable(table) = statement
            && table.query.is_some()
        {
            // CreateTable lacks a CREATE token. Under EXPLAIN use the target's own span.
            let at = root.unwrap_or_else(|| table.name.span().start);
            self.report(
                site,
                at.line as usize,
                RULE,
                format!(
                    "CREATE TABLE AS at SQL line {}, column {} stores query results in {}.",
                    at.line, at.column, table.name
                ),
            );
        }
    }

    pub(super) fn materialized_ctes(&mut self, site: &Site<'a, '_>, query: &Query) {
        // A subquery can have its own WITH even when its parent has none.
        let Some(with) = &query.with else {
            return;
        };
        let explicit = with
            .cte_tables
            .iter()
            .filter(|cte| cte.materialized == Some(CteAsMaterialized::Materialized));
        // Each explicitly materialized CTE can have a separate reason.
        for cte in explicit {
            let name = &cte.alias.name;
            let at = name.span.start;
            self.report(
                site,
                at.line as usize,
                RULE,
                format!(
                    "CTE {name} at SQL line {}, column {} requests AS MATERIALIZED.",
                    at.line, at.column
                ),
            );
        }
    }

    pub(super) fn select_into(&mut self, site: &Site<'a, '_>, select: &Select) {
        // SELECT INTO stores rows in a new table even without a CREATE statement.
        if select.into.is_some() {
            let at = select.select_token.0.span.start;
            self.report(
                site,
                at.line as usize,
                RULE,
                format!(
                    "SELECT INTO at SQL line {}, column {} stores query results in a new table.",
                    at.line, at.column
                ),
            );
        }
    }
}
