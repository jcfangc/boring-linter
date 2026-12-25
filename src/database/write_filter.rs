//! Review each write's own row filter, including writes inside a WITH clause.

use std::ops::ControlFlow;

use sqlparser::ast::helpers::attached_token::AttachedToken;
use sqlparser::ast::{Expr, Spanned, Statement, Value, visit_statements};

use super::{Review, Site, sql_effect::executes_explain};

pub(super) const RULE: u16 = 83;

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
    pub(super) fn write_filter(&mut self, site: &Site<'a, '_>, statement: &Statement) {
        // Other database checks can use the same parse without this extra traversal.
        if !self.selected.is_empty() && !self.selected.contains(&RULE) {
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
            // MERGE actions and ON CONFLICT updates have their own matching semantics.
            match node {
                // FROM can supply values without restricting the target rows.
                Statement::Update(update) => self.check_filter(
                    site,
                    &update.update_token,
                    "UPDATE",
                    update.selection.as_ref(),
                ),
                // A WHERE inside a USING subquery only filters that source.
                Statement::Delete(delete) => self.check_filter(
                    site,
                    &delete.delete_token,
                    "DELETE",
                    delete.selection.as_ref(),
                ),
                // Keep descending through wrappers to find every independent write.
                _ => (),
            }
            ControlFlow::<()>::Continue(())
        });
    }

    fn check_filter(
        &mut self,
        site: &Site<'a, '_>,
        keyword: &AttachedToken,
        operation: &str,
        selection: Option<&Expr>,
    ) {
        // Each CTE can carry its own reason directly above the operation keyword.
        if let Some(cause) = filter_issue(selection) {
            let start = keyword.0.span().start;
            self.report(
                site,
                start.line as usize,
                RULE,
                format!("{operation} {cause}."),
            );
        }
    }
}
