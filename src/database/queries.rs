use std::collections::{HashSet, hash_map::Entry};
use std::ops::ControlFlow;

use sqlparser::ast::{
    Expr, FromTable, JoinConstraint, JoinOperator, Query, Select, Spanned, Statement, TableFactor,
    TableWithJoins, Visit, Visitor,
};

use super::{Review, Site};

fn table_name(table: &TableFactor) -> Option<String> {
    match table {
        TableFactor::Table {
            name, args: None, ..
        } => {
            let mut relation = name.clone();
            for part in &mut relation.0 {
                if let sqlparser::ast::ObjectNamePart::Identifier(id) = part {
                    id.quote_style = Some('"');
                }
            }
            Some(relation.to_string())
        }
        _ => None,
    }
}

fn write_target(statement: &Statement) -> Option<String> {
    match statement {
        Statement::Update(update) => table_name(&update.table.relation),
        Statement::Delete(delete) => {
            let (FromTable::WithFromKeyword(tables) | FromTable::WithoutKeyword(tables)) =
                &delete.from;
            table_name(&tables.first()?.relation)
        }
        _ => None,
    }
}

impl<'a> Review<'a, '_> {
    pub(super) fn queries(
        &mut self,
        site: &Site<'a, '_>,
        line: usize,
        statement: &Statement,
        previous: &HashSet<String>,
        reads: &mut HashSet<String>,
    ) {
        if let Some(target) = write_target(statement)
            && previous.contains(&target)
        {
            self.report(
                site,
                line,
                58,
                format!("This write follows a query reading {target}."),
            );
        }
        let mut visitor = Queries {
            review: self,
            site,
            line,
            reads: matches!(statement, Statement::Query(_)).then_some(reads),
        };
        let _ = statement.visit(&mut visitor);
    }
}

struct Queries<'a, 'cfg, 's> {
    review: &'s mut Review<'a, 'cfg>,
    site: &'s Site<'a, 's>,
    line: usize,
    reads: Option<&'s mut HashSet<String>>,
}

impl Queries<'_, '_, '_> {
    fn derived(&mut self, kind: &'static str, expr: &Expr) {
        let line = match expr.span().start.line {
            0 => self.line,
            n => n as usize,
        };
        // The parser removes whitespace and comments. Fold only unquoted words in the lexer.
        let key = (kind, expr.to_string());
        let first = match self.review.seen.entry(key) {
            Entry::Vacant(slot) => {
                slot.insert((self.site.path, self.site.inline.unwrap_or(line)));
                return;
            }
            Entry::Occupied(slot) => *slot.get(),
        };
        self.review.report(
            self.site,
            line,
            57,
            format!(
                "Repeated {kind} expression, first seen at {}:{}.",
                first.0.display(),
                first.1
            ),
        );
    }

    fn joins(&mut self, source: &TableWithJoins) {
        for join in &source.joins {
            use JoinOperator::*;
            if let Join(JoinConstraint::On(expr))
            | Inner(JoinConstraint::On(expr))
            | Left(JoinConstraint::On(expr))
            | LeftOuter(JoinConstraint::On(expr))
            | Right(JoinConstraint::On(expr))
            | RightOuter(JoinConstraint::On(expr))
            | FullOuter(JoinConstraint::On(expr)) = &join.join_operator
            {
                self.derived("JOIN ON", expr);
            }
        }
    }
}

impl Visitor for Queries<'_, '_, '_> {
    type Break = ();

    fn pre_visit_query(&mut self, query: &Query) -> ControlFlow<()> {
        if !query.locks.is_empty() {
            let line = query.span().start.line as usize;
            self.review.report(
                self.site,
                if line == 0 { self.line } else { line },
                58,
                "This query requests row locks.".into(),
            );
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_table_factor(&mut self, table: &TableFactor) -> ControlFlow<()> {
        if let TableFactor::NestedJoin {
            table_with_joins, ..
        } = table
        {
            self.joins(table_with_joins);
        }
        if let Some(reads) = &mut self.reads
            && let Some(name) = table_name(table)
        {
            reads.insert(name);
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<()> {
        for source in &select.from {
            self.joins(source);
        }
        ControlFlow::Continue(())
    }

    fn pre_visit_expr(&mut self, expr: &Expr) -> ControlFlow<()> {
        match expr {
            Expr::Case { .. } => self.derived("CASE", expr),
            Expr::Exists { .. } => self.derived("EXISTS", expr),
            _ => {}
        }
        ControlFlow::Continue(())
    }
}
