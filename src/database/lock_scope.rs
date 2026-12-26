//! Review the local filter and explicit targets of each PostgreSQL locking SELECT.

use std::collections::HashSet;
use std::ops::ControlFlow;

use sqlparser::ast::{
    BinaryOperator, Expr, Query, Select, SetExpr, TableFactor, TableWithJoins, Value, Visit,
    Visitor,
};
use sqlparser::tokenizer::Location;

use super::{Review, Site};

pub(super) const RULE: u16 = 90;

fn select_scope(mut query: &Query) -> Option<(&Select, bool)> {
    let mut unnamed_target = query.locks.iter().any(|lock| lock.of.is_none());
    // Parentheses can put locking clauses on both sides of the same SELECT.
    while let SetExpr::Query(inner) = query.body.as_ref() {
        query = inner;
        unnamed_target |= query.locks.iter().any(|lock| lock.of.is_none());
    }
    Some((query.body.as_select()?, unnamed_target))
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
        names.insert(name.value.clone());
    }
}

fn add_group(names: &mut HashSet<String>, group: &TableWithJoins) {
    add_source(names, &group.relation);
    // Joined sources can introduce or shadow qualifiers too.
    for join in &group.joins {
        add_source(names, &join.relation);
    }
}

fn source_names(select: &Select) -> HashSet<String> {
    let mut names = HashSet::new();
    // Collect only this SELECT's FROM list, never the body of a derived table.
    for group in &select.from {
        add_group(&mut names, group);
    }
    names
}

struct RowReference<'a> {
    local: &'a HashSet<String>,
    nested: Vec<Option<HashSet<String>>>,
}

impl Visitor for RowReference<'_> {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        // ORDER BY belongs to Query, outside Select. Unknown set scopes mask correlations.
        self.nested
            .push(select_scope(query).map(|(select, _)| source_names(select)));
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
                matches!(parts.as_slice(), [.., name, _]
                    if self.local.contains(&name.value) && self.nested.iter()
                        .all(|scope| scope.as_ref().is_some_and(|s| !s.contains(&name.value))))
            }
            // Literals, parameters and function names alone do not reference a row.
            _ => false,
        };
        // One syntactic reference suffices. Do not estimate selectivity.
        if found {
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
                nested: Vec::new(),
            })
            .is_break(),
    }
}

fn filter_issue(select: &Select) -> Option<&'static str> {
    // JOIN predicates and LIMIT do not supply the locking SELECT's own WHERE.
    let Some(mut expr) = select.selection.as_ref() else {
        return Some("has no WHERE clause");
    };
    // Recognize a literal WHERE TRUE through any number of parentheses.
    while let Expr::Nested(inner) = expr {
        expr = inner;
    }
    // Name the explicit unconditional predicate in the diagnostic.
    if matches!(expr, Expr::Value(value) if value.value == Value::Boolean(true)) {
        return Some("uses WHERE TRUE");
    }
    (!filters_rows(expr, &source_names(select)))
        .then_some("has a WHERE alternative with no visible reference to its own rows")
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
            return;
        }
        // A set operation has no single SELECT whose predicate we can inspect.
        let Some((select, unnamed_target)) = select_scope(query) else {
            return;
        };
        // LockClause lacks a keyword span. Use the SELECT even under WITH.
        let at = select.select_token.0.span.start;
        // The outermost lock has already included any inner clauses.
        if !seen.insert(at) {
            return;
        }
        let multiple = select.from.len() > 1
            || select.from.iter().any(|group| {
                !group.joins.is_empty() || matches!(group.relation, TableFactor::NestedJoin { .. })
            });
        let missing_of = multiple && unnamed_target;
        // Combine both concerns in one finding even with several locking clauses.
        let issue = match (filter_issue(select), missing_of) {
            // One explicit OF cannot narrow a separate unqualified clause.
            (Some(reason), true) => {
                format!("{reason} and has a locking clause without OF for multiple sources")
            }
            // A single source or explicit target leaves only the filter to review.
            (Some(reason), false) => reason.into(),
            // A WHERE cannot identify the intended lock targets.
            (None, true) => "has multiple sources and a locking clause without OF".into(),
            // Visible evidence for both checks ends this review.
            (None, false) => return,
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
