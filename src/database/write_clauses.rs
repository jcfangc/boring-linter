//! Review each write and its clauses, including writes inside WITH.

use sqlparser::ast::{Expr, MergeAction, MergeClause, Spanned, Statement};
use sqlparser::tokenizer::Location;

use super::{Review, Site, actions::keyword, funcs_for_row_filter::row_filter};

pub(super) use boring_linter::consts::WRITE_CLAUSES_FILTER_RULE as FILTER_RULE;
pub(super) use boring_linter::consts::WRITE_CLAUSES_MUTATION_RULE as MUTATION_RULE;
pub(super) use boring_linter::consts::WRITE_CLAUSES_RETURNING_RULE as RETURNING_RULE;

const TRUNCATE: &str = "TRUNCATE";
const UPDATE: &str = "UPDATE";
const DELETE: &str = "DELETE";
const MERGE_UPDATE: &str = "MERGE UPDATE";
const MERGE_DELETE: &str = "MERGE DELETE";

// Each mutating arm has its own action keyword and location.
struct Mutation {
    operation: &'static str,
    start: Location,
}

// Filters and returned rows belong to the same UPDATE or DELETE.
struct Clauses<'a> {
    operation: &'static str,
    start: Location,
    selection: Option<&'a Expr>,
    has_returning: bool,
}

fn merge_mutation(clause: &MergeClause) -> Option<Mutation> {
    // Use the action keyword even when WHEN is on another line.
    match &clause.action {
        // Matched rows can be overwritten.
        MergeAction::Update(update) => Some(Mutation {
            operation: MERGE_UPDATE,
            start: keyword(&update.update_token),
        }),
        // Deletion discards the entire row.
        MergeAction::Delete { delete_token } => Some(Mutation {
            operation: MERGE_DELETE,
            start: keyword(delete_token),
        }),
        // Appending or doing nothing preserves existing rows.
        MergeAction::Insert(_) | MergeAction::DoNothing { .. } => None,
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn write_clauses(
        &mut self,
        site: &Site<'a, '_>,
        // boring:reason[50] Copy the root location to preserve a top-level TRUNCATE keyword.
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
            // No independent WHERE or RETURNING checks apply here.
            return self.report_mutation(site, TRUNCATE, at);
        }
        // Each mutating MERGE action needs its own reason, independent of its predicate.
        if mutation && let Statement::Merge(merge) = node {
            // Retain source order for multiple mutating arms.
            for action in merge.clauses.iter().filter_map(merge_mutation) {
                // Each arm may have an independent local explanation.
                self.report_mutation(site, action.operation, action.start);
            }
            return;
        }
        // Only standalone UPDATE and DELETE nodes own WHERE and RETURNING clauses.
        let write = match node {
            // FROM can supply values without restricting the target rows.
            Statement::Update(update) => Clauses {
                operation: UPDATE,
                start: keyword(&update.update_token),
                selection: update.selection.as_ref(),
                has_returning: update.returning.is_some(),
            },
            // A WHERE inside a USING subquery only filters that source.
            Statement::Delete(delete) => Clauses {
                operation: DELETE,
                start: keyword(&delete.delete_token),
                selection: delete.selection.as_ref(),
                has_returning: delete.returning.is_some(),
            },
            // Keep descending through wrappers to find every independent write.
            _ => return,
        };
        let operation = write.operation;
        let start = write.start;
        // Each CTE can carry its own reason directly above the operation keyword.
        if self.enabled(FILTER_RULE)
            && let Err(cause) = row_filter(write.selection)
        {
            // Report the local predicate gap at the write keyword.
            self.report(
                site,
                start.line as usize,
                FILTER_RULE,
                format!("{operation} {cause}."),
            );
        }
        // A sibling or outer statement cannot return rows on this write's behalf.
        if returning && !write.has_returning {
            // The caller established that this is a business operation.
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
            // Keep mutation review independent of both clause checks.
            self.report_mutation(site, operation, start);
        }
    }

    // boring:reason[50] Copy the SQL location for the rendered message and host mapping.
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
#[cfg(test)]
mod tests_for_merge_mutation;
#[cfg(test)]
mod tests_for_report_mutation;
#[cfg(test)]
mod tests_for_write_clauses;
