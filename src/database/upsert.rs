//! Review each INSERT that can modify a conflicting row.

use std::ops::ControlFlow;

use sqlparser::ast::{OnConflictAction, OnInsert, Statement, visit_statements};

use super::{Review, Site, sql_effect::executes_explain};

pub(super) const RULE: u16 = 82;

impl<'a> Review<'a, '_> {
    pub(super) fn upserts(&mut self, site: &Site<'a, '_>, statement: &Statement) {
        // Skip the extra AST traversal when only other SQL checks were selected.
        if !self.selected.is_empty() && !self.selected.contains(&RULE) {
            return;
        }
        // A WITH clause may contain several independent writes and a final INSERT.
        let _ = visit_statements(statement, |stmt| self.review_upsert(site, stmt));
    }

    fn review_upsert(&mut self, site: &Site<'a, '_>, statement: &Statement) -> ControlFlow<()> {
        // Only an explicitly executed plan can modify rows through EXPLAIN.
        if let Statement::Explain {
            analyze, options, ..
        } = statement
            && executes_explain(*analyze, options.as_deref().unwrap_or_default()) != Some(true)
        {
            return ControlFlow::Break(());
        }
        // DO NOTHING and other INSERT forms leave the conflicting row untouched.
        if let Statement::Insert(insert) = statement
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
        ControlFlow::Continue(())
    }
}
