//! Review each write and its clauses, including writes inside WITH.

use sqlparser::ast::{Expr, MergeAction, MergeClause, Spanned, Statement, Value};
use sqlparser::tokenizer::Location;

use super::{Review, Site};

pub(super) const FILTER_RULE: u16 = 83;
pub(super) const RETURNING_RULE: u16 = 84;
pub(super) const MUTATION_RULE: u16 = 85;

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

fn merge_mutation(clause: &MergeClause) -> Option<(&'static str, Location)> {
    // Use the action keyword even when WHEN is on another line.
    match &clause.action {
        // Matched rows can be overwritten.
        MergeAction::Update(update) => Some(("MERGE UPDATE", update.update_token.0.span.start)),
        // Deletion discards the entire row.
        MergeAction::Delete { delete_token } => Some(("MERGE DELETE", delete_token.0.span.start)),
        // Appending or doing nothing preserves existing rows.
        MergeAction::Insert(_) | MergeAction::DoNothing { .. } => None,
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn write_clauses(
        &mut self,
        site: &Site<'a, '_>,
        root: Option<Location>,
        node: &Statement,
        returning: bool,
    ) {
        let mutation = self.enabled(MUTATION_RULE);
        // For a nested TRUNCATE the parser retains only the location of its targets.
        if mutation
            && let Statement::Truncate(truncate) = node
            && let Some(at) =
                root.or_else(|| truncate.table_names.first().map(|t| t.name.span().start))
        {
            return self.report_mutation(site, "TRUNCATE", at);
        }
        // Each mutating MERGE action needs its own reason, independent of its predicate.
        if mutation && let Statement::Merge(merge) = node {
            merge
                .clauses
                .iter()
                .filter_map(merge_mutation)
                .for_each(|(operation, start)| self.report_mutation(site, operation, start));
            return;
        }
        // Only standalone UPDATE and DELETE nodes own WHERE and RETURNING clauses.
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
            _ => return,
        };
        // Each CTE can carry its own reason directly above the operation keyword.
        if self.enabled(FILTER_RULE)
            && let Some(cause) = filter_issue(selection)
        {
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
        // A filter and returned rows cannot explain why changing the row is necessary.
        if mutation {
            self.report_mutation(site, operation, start);
        }
    }

    fn report_mutation(&mut self, site: &Site<'a, '_>, operation: &str, start: Location) {
        self.report(
            site,
            start.line as usize,
            MUTATION_RULE,
            format!(
                "{operation} at SQL line {}, column {} can change existing rows.",
                start.line, start.column
            ),
        );
    }
}
