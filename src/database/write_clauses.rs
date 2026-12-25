//! Review the WHERE and RETURNING clauses of each write, including writes inside WITH.

use std::ops::ControlFlow;

use sqlparser::ast::{Expr, Statement, Value, visit_statements};

use super::{Review, Site, operation_path::is_business_operation, sql_effect::executes_explain};

pub(super) const FILTER_RULE: u16 = 83;
pub(super) const RETURNING_RULE: u16 = 84;

fn filter_issue(selection: Option<&Expr>) -> Option<&'static str> {
    // A missing filter needs an explanation even when a join is present.
    let Some(mut expr) = selection else {
        return Some("has no WHERE clause");
    };
    // Grouping preserves the literal. Leave casts and computed predicates to review.
    while let Expr::Nested(inner) = expr {
        expr = inner;
    }
    matches!(expr, Expr::Value(value) if value.value == Value::Boolean(true))
        .then_some("uses WHERE TRUE")
}

impl<'a> Review<'a, '_> {
    pub(super) fn write_clauses(&mut self, site: &Site<'a, '_>, statement: &Statement) {
        let filter = self.selected.is_empty() || self.selected.contains(&FILTER_RULE);
        let returning = (self.selected.is_empty() || self.selected.contains(&RETURNING_RULE))
            && is_business_operation(site.path);
        // Both checks share one traversal, skipped when neither applies.
        if !filter && !returning {
            return;
        }
        // Only an explicitly executing plan can modify rows, including in its CTEs.
        if let Statement::Explain {
            analyze, options, ..
        } = statement
            && executes_explain(*analyze, options.as_deref().unwrap_or_default()) != Some(true)
        {
            return;
        }
        let _ = visit_statements(statement, |node| {
            self.review_write(site, node, filter, returning)
        });
    }

    fn review_write(
        &mut self,
        site: &Site<'a, '_>,
        node: &Statement,
        filter: bool,
        returning: bool,
    ) -> ControlFlow<()> {
        // MERGE actions and ON CONFLICT updates have their own matching semantics.
        let (operation, start, selection, has_returning) = match node {
            // FROM can supply values without restricting the target rows.
            Statement::Update(update) => (
                "UPDATE",
                update.update_token.0.span.start,
                update.selection.as_ref(),
                update.returning.is_some(),
            ),
            // A WHERE inside a USING subquery only filters that source.
            Statement::Delete(delete) => (
                "DELETE",
                delete.delete_token.0.span.start,
                delete.selection.as_ref(),
                delete.returning.is_some(),
            ),
            // Keep descending through wrappers to find every independent write.
            _ => return ControlFlow::Continue(()),
        };
        // Each CTE can carry its own reason directly above the operation keyword.
        if filter && let Some(cause) = filter_issue(selection) {
            self.report(
                site,
                start.line as usize,
                FILTER_RULE,
                format!("{operation} {cause}."),
            );
        }
        // A sibling or outer statement cannot return rows on this write's behalf.
        if returning && !has_returning {
            self.report(
                site,
                start.line as usize,
                RETURNING_RULE,
                format!(
                    "{operation} at SQL line {}, column {} has no RETURNING clause.",
                    start.line, start.column
                ),
            );
        }
        ControlFlow::Continue(())
    }
}
