//! Share one traversal and the same execution boundaries across SQL action checks.

use std::ops::ControlFlow;

use sqlparser::ast::{Query, Select, Statement, Visit, Visitor};
use sqlparser::tokenizer::Location;

use super::{
    Review, Site, implicit_actions, operation_path::is_business_operation, query_materialization,
    sql_effect::executes_explain, upsert, write_clauses,
};

impl<'a> Review<'a, '_> {
    pub(super) fn actions(&mut self, site: &Site<'a, '_>, start: Location, statement: &Statement) {
        let returning =
            self.enabled(write_clauses::RETURNING_RULE) && is_business_operation(site.path);
        // A targeted schema or layout check has no reason to walk these expressions.
        if !returning
            && ![
                upsert::RULE,
                write_clauses::FILTER_RULE,
                write_clauses::MUTATION_RULE,
                query_materialization::RULE,
                implicit_actions::RULE,
            ]
            .into_iter()
            .any(|number| self.enabled(number))
        {
            return;
        }
        let _ = statement.visit(&mut Actions {
            review: self,
            site,
            root: Some(start),
            returning,
            skipped_depth: 0,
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

struct Actions<'a, 'cfg, 's> {
    review: &'s mut Review<'a, 'cfg>,
    site: &'s Site<'a, 's>,
    root: Option<Location>,
    returning: bool,
    skipped_depth: usize,
}

impl Visitor for Actions<'_, '_, '_> {
    type Break = ();

    fn pre_visit_statement(&mut self, statement: &Statement) -> ControlFlow<()> {
        let root = self.root.take();
        // Breaking the visitor here would also hide later actions in a list.
        if self.skipped_depth > 0 || skips_source(statement) {
            self.skipped_depth += 1;
            return ControlFlow::Continue(());
        }
        self.review.upsert(self.site, statement);
        self.review
            .write_clauses(self.site, root, statement, self.returning);
        self.review.table_as(self.site, root, statement);
        self.review.implicit_actions(self.site, root, statement);
        ControlFlow::Continue(())
    }

    fn post_visit_statement(&mut self, _: &Statement) -> ControlFlow<()> {
        // Resume at the next sibling when leaving the skipped statement.
        self.skipped_depth = self.skipped_depth.saturating_sub(1);
        ControlFlow::Continue(())
    }

    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        // A subquery may introduce a new set of materialized CTEs.
        if self.skipped_depth == 0 && self.review.enabled(query_materialization::RULE) {
            self.review.materialized_ctes(self.site, query);
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<()> {
        // SELECT INTO stores rows even without an explicit CREATE statement.
        if self.skipped_depth == 0 && self.review.enabled(query_materialization::RULE) {
            self.review.select_into(self.site, select);
        }
        ControlFlow::Continue(())
    }
}
