//! Review explicit materialization of PostgreSQL query results.

use sqlparser::ast::{CteAsMaterialized, Query, Select, Spanned, Statement};
use sqlparser::tokenizer::Location;

use super::{Review, Site};

pub(super) use boring_linter::consts::QUERY_MATERIALIZATION_RULE as RULE;

impl<'a> Review<'a, '_> {
    pub(super) fn table_as(
        &mut self,
        site: &Site<'a, '_>,
        // boring:reason[50] Copy the optional outer keyword position when available.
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
            // No CTE declarations are present.
            return;
        };
        let explicit = with
            .cte_tables
            .iter()
            .filter(|cte| cte.materialized == Some(CteAsMaterialized::Materialized));
        // Each explicitly materialized CTE can have a separate reason.
        for cte in explicit {
            // The alias is the parser’s stable anchor for this CTE.
            let alias = &cte.alias;
            let name = &alias.name;
            let span = name.span;
            let at = span.start;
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
            // Anchor the materialization on its own SELECT.
            let at = super::actions::keyword(&select.select_token);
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
#[cfg(test)]
mod tests_for_materialized_ctes;
#[cfg(test)]
mod tests_for_select_into;
#[cfg(test)]
mod tests_for_table_as;
