//! Track repeated derivations and adjacent reads of physical relations.
use super::{
    funcs_for_relation_key::relation_key,
    read_scope::{CteScope, physical, table_commands},
};
use std::path::Path;
const DERIVATION: u16 = 57;
const ATOMIC: u16 = 58;
const OUTER: usize = 0;
const UNKNOWN: u64 = 0;
const LEVEL: usize = 1;
const LOCK: &str = "This query requests row locks.";
const JOIN: &str = "JOIN ON";
const CASE: &str = "CASE";
const EXISTS: &str = "EXISTS";

use std::collections::{HashSet, hash_map::Entry};
use std::ops::ControlFlow;

use sqlparser::ast::{
    Expr, FromTable, JoinConstraint, JoinOperator, Query, Select, SetExpr, Spanned, Statement,
    TableFactor, TableWithJoins, Visit, Visitor,
};

use super::{Review, Site};

fn table_name(table: &TableFactor) -> Option<String> {
    // Only a named relation can match a subsequent write target.
    match table {
        // Table functions do not imply access to their namesake.
        TableFactor::Table {
            name, args: None, ..
        } => relation_key(name),
        // Derived tables are visited separately.
        _ => None,
    }
}

// WITH wraps writes in Query too. Classify adjacency by the outer operation,
// while still walking the whole tree for joins, expressions and row locks.
fn main_statement(statement: &Statement) -> &Statement {
    // Direct commands already identify the outer operation.
    let Statement::Query(query) = statement else {
        // No query wrapper to unwrap.
        return statement;
    };
    // Inspect only the main statement, not writes nested inside WITH.
    match query.body.as_ref() {
        // Each data-changing body breaks adjacency with a later write.
        SetExpr::Update(write)
        | SetExpr::Delete(write)
        | SetExpr::Insert(write)
        | SetExpr::Merge(write) => write,
        // Set expressions and SELECT retain their query identity.
        _ => statement,
    }
}

fn write_target(statement: &Statement) -> Option<String> {
    // Adjacency concerns changes to existing rows only.
    match statement {
        // FROM sources do not own the updated row.
        Statement::Update(update) => {
            // Isolate the assignment target.
            let table = &update.table;
            table_name(&table.relation)
        }
        // USING sources are read-only.
        Statement::Delete(delete) => {
            // Both FROM variants identify the target first.
            let (FromTable::WithFromKeyword(tables) | FromTable::WithoutKeyword(tables)) =
                &delete.from;
            table_name(&tables.first()?.relation)
        }
        // Appends, DDL and queries are not candidate adjacent writes.
        _ => None,
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn queries(
        &mut self,
        site: &Site<'a, '_>,
        line: usize,
        statement: &Statement,
        reads: &mut HashSet<String>,
    ) {
        let atomic = self.enabled(ATOMIC);
        let derived = self.enabled(DERIVATION);
        // Other SQL rules need neither derivations nor query locks.
        if !atomic && !derived {
            // Avoid walking a second AST for unrelated selections.
            return;
        }
        let main = main_statement(statement);
        // An empty preceding read set cannot establish a conflict.
        if atomic
            && !reads.is_empty()
            && let Some(target) = write_target(main)
            && reads.contains(&target)
        {
            // Anchor the explanation on the modifying statement.
            self.report(
                site,
                line,
                ATOMIC,
                format!("This write follows a query reading {target}."),
            );
        }
        // Reuse capacity while breaking adjacency at every statement boundary.
        reads.clear();
        let mut visitor = Queries {
            review: self,
            site,
            line,
            atomic,
            derived,
            reads: (atomic && matches!(main, Statement::Query(_))).then_some(reads),
            // boring:reason[24] Store at most one CTE frame per active query level.
            scopes: Vec::new(),
            select_depth: OUTER,
            // boring:reason[24] Sort this statement’s expressions by source line before comparing them.
            derivations: Vec::new(),
        };
        let _ = statement.visit(&mut visitor);
        // The visitor sees outer JOINs before subqueries in the SELECT list.
        visitor.derivations.sort_by_key(|item| item.line);
        // Register duplicates in physical source order.
        for item in visitor.derivations {
            // Transfer each normalized expression once into the global index.
            self.record_derivation(site, item);
        }
        // boring:reason[51] The visitor gathers sites until the final sort and transfers them in source order.
    }

    // boring:reason[50] Move the expression string into the index without a second copy.
    fn record_derivation(&mut self, site: &Site<'a, '_>, item: Derivation) {
        let key = Expression {
            kind: item.kind,
            text: item.expression,
        };
        // One stable first site suffices for all later repetitions.
        let first = match self.seen.entry(key) {
            // Preserve the original file and its SQL or Rust line.
            Entry::Vacant(slot) => {
                // Do not report the first occurrence as a duplicate.
                slot.insert(Origin {
                    path: site.path,
                    line: site.inline.unwrap_or(item.line),
                });
                return;
            }
            // Later occurrences point directly to the original.
            Entry::Occupied(slot) => *slot.get(),
        };
        self.report(
            site,
            item.line,
            DERIVATION,
            format!(
                "Repeated {} expression, first seen at {}:{}.",
                item.kind,
                first.path.display(),
                first.line
            ),
        );
    }
}

/// Distinguish identical renderings used in different SQL constructs.
#[derive(Eq, Hash, PartialEq)]
pub(super) struct Expression {
    kind: &'static str,
    text: String,
}
/// Map a first occurrence back to its original input file.
#[derive(Clone, Copy)]
pub(super) struct Origin<'a> {
    path: &'a Path,
    line: usize,
}

/// Pending expression before source-order sorting.
struct Derivation {
    line: usize,
    kind: &'static str,
    expression: String,
}

/// Maintain one statement's SELECT depth, CTE visibility and expression order.
struct Queries<'a, 'cfg, 's> {
    atomic: bool,
    derived: bool,
    scopes: Vec<CteScope>,
    review: &'s mut Review<'a, 'cfg>,
    site: &'s Site<'a, 's>,
    line: usize,
    reads: Option<&'s mut HashSet<String>>,
    select_depth: usize,
    derivations: Vec<Derivation>,
}

impl Queries<'_, '_, '_> {
    fn derived(&mut self, kind: &'static str, expr: &Expr) {
        let start = expr.span().start;
        // Some parser nodes have no concrete location.
        let line = match start.line {
            // Fall back to the containing statement.
            UNKNOWN => self.line,
            // Keep the expression line when available.
            n => n as usize,
        };
        // The parser removes whitespace and comments. Fold only unquoted words in the lexer.
        self.derivations.push(Derivation {
            line,
            kind,
            expression: expr.to_string(),
        });
    }

    fn joins(&mut self, source: &TableWithJoins) {
        // Each explicit join predicate is independently reusable.
        for join in &source.joins {
            use JoinOperator::*;
            // boring:reason[25] Only ON clauses contain an expression to compare.
            if let Join(JoinConstraint::On(expr))
            | Inner(JoinConstraint::On(expr))
            | Left(JoinConstraint::On(expr))
            | LeftOuter(JoinConstraint::On(expr))
            | Right(JoinConstraint::On(expr))
            | RightOuter(JoinConstraint::On(expr))
            | FullOuter(JoinConstraint::On(expr)) = &join.join_operator
            {
                // Exclude implicit joins without a predicate.
                self.derived(JOIN, expr);
            }
        }
    }
}

impl Visitor for Queries<'_, '_, '_> {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        // Only read-producing queries need a scoped adjacency index.
        if self.reads.is_some() {
            // Nested WITH clauses shadow only within their own query.
            self.scopes.push(CteScope::new(query));
        }
        // Locking is independent of whether the following statement writes.
        if self.atomic && !query.locks.is_empty() {
            // Preserve the original source line for inline SQL.
            let start = query.span().start;
            // Resolve the lock location before reporting it.
            let line = match start.line {
                // Unknown spans inherit the statement position.
                UNKNOWN => self.line,
                // Use the query's own location for nested locks.
                n => n as usize,
            };
            self.review.report(self.site, line, ATOMIC, LOCK.into());
        }
        ControlFlow::Continue(())
    }

    fn post_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        // Resolve TABLE only after all sibling CTE bodies are complete.
        if let Some(reads) = &mut self.reads {
            // TABLE set expressions have no table-factor callback.
            table_commands(&query.body, &mut |item| {
                // Ignore aliases and unresolved names while preserving explicit schema components.
                if let Some(name) = item.filter(|name| physical(&self.scopes, name))
                    && let Some(key) = relation_key(&name)
                {
                    // A set operand can provide the same evidence as FROM.
                    reads.insert(key);
                }
            });
            self.scopes.pop();
            // Finishing a child may make its alias visible to later siblings.
            if let Some(parent) = self.scopes.last_mut() {
                // Child identity distinguishes a CTE from an ordinary subquery.
                parent.complete(query);
            }
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_table_factor(&mut self, table: &TableFactor) -> ControlFlow<()> {
        // Avoid counting UPDATE targets in data-modifying CTEs as reads.
        if self.select_depth == OUTER {
            // Only SELECT inputs participate in adjacency.
            return ControlFlow::Continue(());
        }
        // Parenthesized joins are not direct members of the SELECT list.
        if self.derived
            && let TableFactor::NestedJoin {
                table_with_joins, ..
            } = table
        {
            // Visit each nested ON expression once.
            self.joins(table_with_joins);
        }
        // A visible alias cannot be the physical target of a later statement.
        if let Some(reads) = &mut self.reads
            && let TableFactor::Table {
                name, args: None, ..
            } = table
            && physical(&self.scopes, name)
            && let Some(key) = relation_key(name)
        {
            // Deduplicate repeated references within this statement.
            reads.insert(key);
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<()> {
        self.select_depth += LEVEL;
        // Avoid expression rendering when only adjacency checks are requested.
        if self.derived {
            // Comma-separated inputs can each have their own joins.
            for source in &select.from {
                // Inspect immediate joins before nested factors.
                self.joins(source);
            }
        }
        ControlFlow::Continue(())
    }

    fn post_visit_select(&mut self, _: &Select) -> ControlFlow<()> {
        self.select_depth -= LEVEL;
        ControlFlow::Continue(())
    }

    fn pre_visit_expr(&mut self, expr: &Expr) -> ControlFlow<()> {
        // Normalize expressions only for the repeated-derivation check.
        if self.derived {
            // Keep branch and existence tests in separate comparison groups.
            match expr {
                // A CASE expression computes an explicit conditional result.
                Expr::Case { .. } => self.derived(CASE, expr),
                // An existence query derives a boolean.
                Expr::Exists { .. } => self.derived(EXISTS, expr),
                // Ordinary projections do not enter the derivation index.
                _ => {}
            }
        }
        ControlFlow::Continue(())
    }
}
#[cfg(test)]
mod tests_for_derived;
#[cfg(test)]
mod tests_for_joins;
#[cfg(test)]
mod tests_for_main_statement;
#[cfg(test)]
mod tests_for_post_visit_query;
#[cfg(test)]
mod tests_for_post_visit_select;
#[cfg(test)]
mod tests_for_pre_visit_expr;
#[cfg(test)]
mod tests_for_pre_visit_query;
#[cfg(test)]
mod tests_for_pre_visit_select;
#[cfg(test)]
mod tests_for_pre_visit_table_factor;
#[cfg(test)]
mod tests_for_queries;
#[cfg(test)]
mod tests_for_record_derivation;
#[cfg(test)]
mod tests_for_table_name;
#[cfg(test)]
mod tests_for_write_target;
