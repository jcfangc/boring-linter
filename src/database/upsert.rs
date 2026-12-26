//! Distinguish overwriting a conflicting row from ignoring an unspecified conflict.

use sqlparser::ast::{OnConflictAction, OnInsert, Statement};

use super::{Review, Site};

pub(super) const OVERWRITE_RULE: u16 = 82;
pub(super) const TARGET_RULE: u16 = 93;

impl<'a> Review<'a, '_> {
    pub(super) fn upsert(&mut self, site: &Site<'a, '_>, statement: &Statement) {
        // MERGE actions have separate semantics even when they contain DO NOTHING.
        let Statement::Insert(insert) = statement else {
            return;
        };
        // Plain inserts leave constraint violations to the database.
        let Some(OnInsert::OnConflict(conflict)) = &insert.on else {
            return;
        };
        // Each conflict action has one independent review decision.
        let (rule, effect) = match (&conflict.action, &conflict.conflict_target) {
            // Narrowing the target still permits a change to an existing row.
            (OnConflictAction::DoUpdate(_), _) => (
                OVERWRITE_RULE,
                "uses ON CONFLICT DO UPDATE and can overwrite a conflicting row",
            ),
            // Even a unique index added later could cause this insert to be skipped.
            (OnConflictAction::DoNothing, None) => (
                TARGET_RULE,
                "uses ON CONFLICT DO NOTHING without a target and can silently skip unrelated conflicts",
            ),
            // Column targets and named constraints both make the intended scope explicit.
            (OnConflictAction::DoNothing, Some(_)) => return,
        };
        // SQLx may map several writes to the same Rust argument line.
        if self.enabled(rule) {
            let at = insert.insert_token.0.span.start;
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
