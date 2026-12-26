//! Review declarations that change how PostgreSQL handles later statements.

use sqlparser::ast::{Spanned, Statement};
use sqlparser::tokenizer::Location;

use super::{Review, Site};

pub(super) const RULE: u16 = 87;

impl<'a> Review<'a, '_> {
    pub(super) fn implicit_actions(
        &mut self,
        site: &Site<'a, '_>,
        root: Option<Location>,
        statement: &Statement,
    ) {
        // Avoid rendering identifiers when the caller selected other checks.
        if !self.enabled(RULE) {
            return;
        }
        // SQL positions distinguish declarations sharing one SQLx argument.
        let (start, action) = match statement {
            // The trigger function's effects are outside the declaration.
            Statement::CreateTrigger(trigger) => (
                root.unwrap_or_else(|| trigger.name.span().start),
                format!(
                    "CREATE TRIGGER {} on {} registers an automatic function call",
                    trigger.name, trigger.table_name
                ),
            ),
            // Even INSTEAD NOTHING can suppress the original operation.
            Statement::CreateRule(rule) => (
                root.unwrap_or(rule.name.span.start),
                format!(
                    "CREATE RULE {} registers an automatic rewrite for {} on {}",
                    rule.name, rule.event, rule.table_name
                ),
            ),
            // Ignore removals, renames and opaque string bodies.
            _ => return,
        };
        let cause = format!(
            "{action} (SQL line {}, column {}).",
            start.line, start.column
        );
        self.report(site, start.line as usize, RULE, cause);
    }
}
