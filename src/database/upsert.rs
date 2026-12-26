//! Review each INSERT that can modify a conflicting row.

use sqlparser::ast::{OnConflictAction, OnInsert, Statement};

use super::{Review, Site};

pub(super) const RULE: u16 = 82;

impl<'a> Review<'a, '_> {
    pub(super) fn upsert(&mut self, site: &Site<'a, '_>, statement: &Statement) {
        // DO NOTHING and other INSERT forms leave the conflicting row untouched.
        if self.enabled(RULE)
            && let Statement::Insert(insert) = statement
            && let Some(OnInsert::OnConflict(conflict)) = &insert.on
            && matches!(conflict.action, OnConflictAction::DoUpdate(_))
        {
            // SQLx may map several writes to the same Rust argument line.
            let at = insert.insert_token.0.span.start;
            self.report(
                site,
                at.line as usize,
                RULE,
                format!(
                    "INSERT at SQL line {}, column {} uses ON CONFLICT DO UPDATE and can overwrite a conflicting row.",
                    at.line, at.column
                ),
            );
        }
    }
}
