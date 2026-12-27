//! Review declarations that change how PostgreSQL handles later statements.

use sqlparser::ast::{Spanned, Statement};
use sqlparser::tokenizer::Location;

use super::{Review, Site};

pub(super) use boring_linter::consts::IMPLICIT_ACTIONS_RULE as RULE;

impl<'a> Review<'a, '_> {
    pub(super) fn implicit_actions(
        &mut self,
        site: &Site<'a, '_>,
        // boring:reason[50] The optional statement location is Copy.
        root: Option<Location>,
        statement: &Statement,
    ) {
        // Avoid rendering identifiers when the caller selected other checks.
        if !self.enabled(RULE) {
            // Avoid allocating messages for unrelated rule selections.
            return;
        }
        // SQL positions distinguish declarations sharing one SQLx argument.
        let start;
        // Render the action only after determining the declaration kind.
        let action = match statement {
            // The trigger function's effects are outside the declaration.
            Statement::CreateTrigger(trigger) => {
                // Nested declarations lack a CREATE span.
                start = root.unwrap_or_else(|| trigger.name.span().start);
                format!(
                    "CREATE TRIGGER {} on {} registers an automatic function call",
                    trigger.name, trigger.table_name
                )
            }
            // Even INSTEAD NOTHING can suppress the original operation.
            Statement::CreateRule(rule) => {
                // Use the rule name when no root keyword is available.
                let name = &rule.name;
                let span = name.span;
                start = root.unwrap_or(span.start);
                format!(
                    "CREATE RULE {} registers an automatic rewrite for {} on {}",
                    rule.name, rule.event, rule.table_name
                )
            }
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
#[cfg(test)]
mod tests_for_implicit_actions;
