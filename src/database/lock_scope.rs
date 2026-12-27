//! Review the local filter and explicit targets of each PostgreSQL locking SELECT.

use std::collections::HashSet;
use std::ops::ControlFlow;

use sqlparser::ast::{
    BinaryOperator, Expr, Query, Select, SetExpr, TableFactor, TableWithJoins, Value, Visit,
    Visitor,
};
use sqlparser::tokenizer::Location;

use super::{Review, Site, actions::keyword, funcs_for_row_filter::row_filter};

pub(super) use boring_linter::consts::LOCK_SCOPE_RULE as RULE;

const ONE: usize = 1;
const NO_REFERENCE: &str = "has a WHERE alternative with no visible reference to its own rows";
const NO_TARGET: &str = "has multiple sources and a locking clause without OF";

// Query parentheses can distribute locks over several AST levels.
struct Scope<'a> {
    select: &'a Select,
    unnamed_target: bool,
}

fn select_scope(mut query: &Query) -> Option<Scope<'_>> {
    let mut unnamed_target = query.locks.iter().any(|lock| lock.of.is_none());
    // Parentheses can put locking clauses on both sides of the same SELECT.
    while let SetExpr::Query(inner) = query.body.as_ref() {
        // Preserve unqualified locking clauses at every level.
        query = inner;
        unnamed_target |= query.locks.iter().any(|lock| lock.of.is_none());
    }
    Some(Scope {
        select: query.body.as_select()?,
        unnamed_target,
    })
    // boring:reason[51] Only the innermost query identifies the SELECT covered by all locks.
}

fn add_source(names: &mut HashSet<String>, factor: &TableFactor) {
    // An alias hides the original source name, including a whole parenthesized join.
    let name = match factor {
        // The schema name is not the qualifier in a table.column reference.
        TableFactor::Table {
            name, alias: None, ..
        } => name.0.last().and_then(|part| part.as_ident()),
        // Parentheses alone preserve both sides' names.
        TableFactor::NestedJoin {
            table_with_joins,
            alias: None,
        } => {
            // Recursively expose all unaliased join components.
            return add_group(names, table_with_joins);
        }
        // Only a visible name can establish a qualified correlation.
        TableFactor::Table { alias, .. }
        | TableFactor::Derived { alias, .. }
        | TableFactor::Function { alias, .. }
        | TableFactor::TableFunction { alias, .. }
        | TableFactor::UNNEST { alias, .. }
        | TableFactor::NestedJoin { alias, .. } => alias.as_ref().map(|a| &a.name),
        // Avoid guessing names for other dialects.
        _ => None,
    };
    // Unnamed expressions do not introduce qualifiers.
    if let Some(name) = name {
        // One entry per visible qualifier is enough for shadow checks.
        names.insert(name.value.clone());
    }
}

fn add_group(names: &mut HashSet<String>, group: &TableWithJoins) {
    add_source(names, &group.relation);
    // Joined sources can introduce or shadow qualifiers too.
    for join in &group.joins {
        // Include every joined relation in this scope.
        add_source(names, &join.relation);
    }
}

fn source_names(select: &Select) -> HashSet<String> {
    // boring:reason[24] Index qualifiers once per SELECT for repeated predicate and shadow lookups.
    let mut names = HashSet::new();
    // Collect only this SELECT's FROM list, never the body of a derived table.
    for group in &select.from {
        // Each group may contain its own joins.
        add_group(&mut names, group);
    }
    names
    // boring:reason[51] Return the union only after traversing every FROM group.
}

// Track outer aliases and the nested query scopes that may shadow them.
struct RowReference<'a> {
    local: &'a HashSet<String>,
    nested: Vec<Option<HashSet<String>>>,
}

impl Visitor for RowReference<'_> {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        // ORDER BY belongs to Query, outside Select. Unknown set scopes mask correlations.
        self.nested
            .push(select_scope(query).map(|scope| source_names(scope.select)));
        ControlFlow::Continue(())
    }

    fn post_visit_query(&mut self, _: &Query) -> ControlFlow<()> {
        self.nested.pop();
        ControlFlow::Continue(())
    }

    fn pre_visit_expr(&mut self, expr: &Expr) -> ControlFlow<()> {
        // A nested SELECT must explicitly reference a visible outer source.
        let found = match expr {
            // Schema information would be needed to resolve a bare name in a subquery.
            Expr::Identifier(_) => self.nested.is_empty(),
            // Retain correlations but exclude an inner table reusing the same alias.
            Expr::CompoundIdentifier(parts) => {
                // Only a qualifier visible through all inner scopes proves correlation.
                matches!(parts.as_slice(), [.., name, _]
                    if self.local.contains(&name.value) && self.nested.iter()
                        .all(|scope| scope.as_ref().is_some_and(|s| !s.contains(&name.value))))
            }
            // Literals, parameters and function names alone do not reference a row.
            _ => false,
        };
        // One syntactic reference suffices. Do not estimate selectivity.
        if found {
            // A second reference cannot change the decision.
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    }
}

fn filters_rows(expr: &Expr, local: &HashSet<String>) -> bool {
    // Follow the WHERE's logical branches without evaluating arbitrary predicates.
    match expr {
        // Grouping alone cannot change which alternatives need a row reference.
        Expr::Nested(inner) => filters_rows(inner, local),
        // Both conditions are required, so either can restrict the result.
        Expr::BinaryOp {
            left,
            op: BinaryOperator::And,
            right,
        } => filters_rows(left, local) || filters_rows(right, local),
        // Either branch can admit a row without the other.
        Expr::BinaryOp {
            left,
            op: BinaryOperator::Or,
            right,
        } => filters_rows(left, local) && filters_rows(right, local),
        // Literal FALSE cannot admit any rows.
        Expr::Value(value) => value.value == Value::Boolean(false),
        // A visitor can break inside a subquery. Keep its scopes local to this branch.
        _ => expr
            .visit(&mut RowReference {
                local,
                // boring:reason[24] Retain only active subquery frames to restore shadowed aliases on exit.
                nested: Vec::new(),
            })
            .is_break(),
    }
}

fn filter_issue(select: &Select) -> Option<&'static str> {
    // A join predicate or LIMIT does not replace the SELECT's own WHERE.
    match row_filter(select.selection.as_ref()) {
        // Missing or unconditional filters need no qualifier index.
        Err(issue) => Some(issue),
        // A locking read additionally needs a visible connection to local rows.
        Ok(expr) => (!filters_rows(expr, &source_names(select))).then_some(NO_REFERENCE),
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn lock_scope(
        &mut self,
        site: &Site<'a, '_>,
        query: &Query,
        seen: &mut HashSet<Location>,
    ) {
        // Only a query with a locking clause needs a scope check.
        if query.locks.is_empty() {
            // Unlocked reads are outside this rule.
            return;
        }
        // A set operation has no single SELECT whose predicate we can inspect.
        let Some(scope) = select_scope(query) else {
            // No unique SELECT can own this review.
            return;
        };
        // LockClause lacks a keyword span. Use the SELECT even under WITH.
        let select = scope.select;
        let at = keyword(&select.select_token);
        // The outermost lock has already included any inner clauses.
        if !seen.insert(at) {
            // Avoid a duplicate at the same physical keyword.
            return;
        }
        let multiple = select.from.len() > ONE
            || select.from.iter().any(|group| {
                // A parenthesized join still contains multiple sources.
                !group.joins.is_empty() || matches!(group.relation, TableFactor::NestedJoin { .. })
            });
        let missing_of = multiple && scope.unnamed_target;
        // Combine both concerns in one finding even with several locking clauses.
        let issue = if let Some(reason) = filter_issue(select) {
            // One explicit OF cannot narrow a separate unqualified clause.
            if missing_of {
                // Include both independent gaps in the message.
                format!("{reason} and has a locking clause without OF for multiple sources")
            } else {
                // An explicit target leaves only the filter to review.
                reason.into()
            }
        } else if missing_of {
            // A WHERE cannot identify the intended lock targets.
            NO_TARGET.into()
        } else {
            // Visible evidence suffices for both checks.
            return;
        };
        self.report(
            site,
            at.line as usize,
            RULE,
            format!(
                "Locking SELECT at SQL line {}, column {} {issue}.",
                at.line, at.column
            ),
        );
    }
}
#[cfg(test)]
mod tests_for_add_group;
#[cfg(test)]
mod tests_for_add_source;
#[cfg(test)]
mod tests_for_filter_issue;
#[cfg(test)]
mod tests_for_filters_rows;
#[cfg(test)]
mod tests_for_lock_scope;
#[cfg(test)]
mod tests_for_post_visit_query;
#[cfg(test)]
mod tests_for_pre_visit_expr;
#[cfg(test)]
mod tests_for_pre_visit_query;
#[cfg(test)]
mod tests_for_select_scope;
#[cfg(test)]
mod tests_for_source_names;
