//! Distinguish overwriting a conflicting row from ignoring an unspecified conflict.

use sqlparser::ast::{OnConflictAction, OnInsert, Statement};

use super::{Review, Site};

pub(super) use boring_linter::consts::UPSERT_OVERWRITE_RULE as OVERWRITE_RULE;
pub(super) use boring_linter::consts::UPSERT_TARGET_RULE as TARGET_RULE;

const OVERWRITE: &str = "uses ON CONFLICT DO UPDATE and can overwrite a conflicting row";
const UNSPECIFIED: &str =
    "uses ON CONFLICT DO NOTHING without a target and can silently skip unrelated conflicts";

impl<'a> Review<'a, '_> {
    pub(super) fn upsert(&mut self, site: &Site<'a, '_>, statement: &Statement) {
        // MERGE actions have separate semantics even when they contain DO NOTHING.
        let Statement::Insert(insert) = statement else {
            // Other writes have no INSERT conflict policy.
            return;
        };
        // Plain inserts leave constraint violations to the database.
        let Some(OnInsert::OnConflict(conflict)) = &insert.on else {
            // No explicit conflict handling.
            return;
        };
        // Each conflict action has one independent review decision.
        let rule;
        // Overwriting and ignoring without a target require separate reasons.
        let effect = match &conflict.action {
            // Narrowing the target still permits a change to an existing row.
            OnConflictAction::DoUpdate(_) => {
                // Every update action can replace conflicting data.
                rule = OVERWRITE_RULE;
                OVERWRITE
            }
            // Future unique indexes could silently suppress an untargeted insert.
            OnConflictAction::DoNothing => {
                // Named constraints and column targets explicitly limit this action.
                if conflict.conflict_target.is_some() {
                    // The caller named the conflict to ignore.
                    return;
                }
                rule = TARGET_RULE;
                UNSPECIFIED
            }
        };
        // SQLx may map several writes to the same Rust argument line.
        if self.enabled(rule) {
            // Keep the precise SQL position in the cause.
            let at = super::actions::keyword(&insert.insert_token);
            self.report(
                site,
                at.line as usize,
                rule,
                format!(
                    "INSERT at SQL line {}, column {} {effect}.",
                    at.line, at.column
                ),
            );
        }
    }
}
#[cfg(test)]
mod tests_for_upsert;
