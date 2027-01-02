//! Share one traversal and the same execution boundaries across SQL action checks.

use std::collections::HashSet;
use std::ops::ControlFlow;

use sqlparser::ast::helpers::attached_token::AttachedToken;
use sqlparser::ast::{Query, Select, Statement, Visit, Visitor};
use sqlparser::tokenizer::Location;

use super::{
    Review, Site, implicit_actions, lock_scope, operation_path::is_business_operation,
    query_materialization, shared_writes, sql_effect::executes_explain, update_evidence, upsert,
    write_clauses,
};

const ACTIVE: usize = 0;
const LEVEL: usize = 1;

/// Preserve the database keyword location even for nested actions inside one Rust line.
pub(super) fn keyword(token: &AttachedToken) -> Location {
    let raw = &token.0;
    let span = raw.span;
    span.start
}

impl<'a> Review<'a, '_> {
    // boring:reason[50] Copy the root statement location into the single-use visitor.
    pub(super) fn actions(&mut self, site: &Site<'a, '_>, start: Location, statement: &Statement) {
        let relative = self
            .package_root
            .and_then(|base| site.path.strip_prefix(base).ok())
            .unwrap_or(site.path);
        let business = is_business_operation(relative);
        let returning = self.enabled(write_clauses::RETURNING_RULE) && business;
        let shared = business
            && (self.enabled(shared_writes::SHARED_RULE) || self.enabled(shared_writes::TEST_RULE));
        let updates = self.enabled(update_evidence::OVERWRITE_RULE)
            || self.enabled(update_evidence::UNGUARDED_RULE);
        // A targeted schema or layout check has no reason to walk these expressions.
        if !returning
            && !shared
            && !updates
            && ![
                upsert::OVERWRITE_RULE,
                upsert::TARGET_RULE,
                write_clauses::FILTER_RULE,
                write_clauses::MUTATION_RULE,
                query_materialization::RULE,
                implicit_actions::RULE,
                lock_scope::RULE,
            ]
            .into_iter()
            .any(|number| self.enabled(number))
        {
            // Other checks do not need an action visitor.
            return;
        }
        let _ = statement.visit(&mut Actions {
            review: self,
            site,
            root: Some(start),
            returning,
            shared,
            updates,
            // boring:reason[24] Deduplicate locking clauses by SELECT location within this statement only.
            seen_lock_selects: HashSet::new(),
            skipped_depth: ACTIVE,
        });
    }
}

fn skips_source(statement: &Statement) -> bool {
    // Exclude only explicit syntax that leaves the underlying SQL unevaluated.
    match statement {
        // An executing plan can still contain several independent writes.
        Statement::Explain {
            analyze, options, ..
        } => executes_explain(*analyze, options.as_deref().unwrap_or_default()) != Some(true),
        // A structure-only copy does not need the rows of its source query.
        Statement::CreateTable(table) => table.with_data.as_ref().is_some_and(|data| !data.data),
        // SQL bodies exposed by the parser are reviewable even inside a declaration.
        _ => false,
    }
}

// Retain a root position and the execution context of the current SQL subtree.
struct Actions<'a, 'cfg, 's> {
    review: &'s mut Review<'a, 'cfg>,
    site: &'s Site<'a, 's>,
    root: Option<Location>,
    returning: bool,
    shared: bool,
    updates: bool,
    seen_lock_selects: HashSet<Location>,
    skipped_depth: usize,
}

impl Visitor for Actions<'_, '_, '_> {
    type Break = ();

    fn pre_visit_statement(&mut self, statement: &Statement) -> ControlFlow<()> {
        let root = self.root.take();
        // Breaking the visitor here would also hide later actions in a list.
        if self.skipped_depth > ACTIVE || skips_source(statement) {
            // Balance the exit callback even for descendants of an inactive statement.
            self.skipped_depth += LEVEL;
            return ControlFlow::Continue(());
        }
        self.review.upsert(self.site, statement);
        self.review
            .write_clauses(self.site, root, statement, self.returning);
        self.review.table_as(self.site, root, statement);
        self.review.implicit_actions(self.site, root, statement);
        // Local guard analysis is independent of which other operations are visible.
        if self.updates
            && let Statement::Update(update) = statement
        {
            // Check only the assignments belonging to this UPDATE.
            self.review.update_evidence(self.site, update);
        }
        // A local reason never removes evidence needed by another operation.
        if self.shared {
            // Keep the site available for later cross-operation comparisons.
            let review = &mut *self.review;
            review.shared_writes.observe(self.site, statement);
        }
        ControlFlow::Continue(())
    }

    fn post_visit_statement(&mut self, _: &Statement) -> ControlFlow<()> {
        // Resume at the next sibling when leaving the skipped statement.
        self.skipped_depth = self.skipped_depth.saturating_sub(LEVEL);
        ControlFlow::Continue(())
    }

    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        // Each locking read has its own filter and relation scope.
        if self.skipped_depth == ACTIVE && self.review.enabled(lock_scope::RULE) {
            // Share the seen set across nested query wrappers.
            self.review
                .lock_scope(self.site, query, &mut self.seen_lock_selects);
        }
        // A subquery may introduce a new set of materialized CTEs.
        if self.skipped_depth == ACTIVE && self.review.enabled(query_materialization::RULE) {
            // Include explicit materialization in nested WITH clauses.
            self.review.materialized_ctes(self.site, query);
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<()> {
        // SELECT INTO stores rows even without an explicit CREATE statement.
        if self.skipped_depth == ACTIVE && self.review.enabled(query_materialization::RULE) {
            // Preserve the individual SELECT keyword as the review site.
            self.review.select_into(self.site, select);
        }
        ControlFlow::Continue(())
    }
}
#[cfg(test)]
mod tests_for_actions;
#[cfg(test)]
mod tests_for_keyword;
#[cfg(test)]
mod tests_for_post_visit_statement;
#[cfg(test)]
mod tests_for_pre_visit_query;
#[cfg(test)]
mod tests_for_pre_visit_select;
#[cfg(test)]
mod tests_for_pre_visit_statement;
#[cfg(test)]
mod tests_for_skips_source;
