//! Classify the explicit effect of a parsed PostgreSQL statement.

use sqlparser::ast::{CopySource, Expr, Select, Statement, Value, Visit, Visitor};
use std::ops::ControlFlow;

pub(super) enum Effect {
    Read,
    Write(&'static str),
    Neutral,
    Unknown,
}

fn direct_write(statement: &Statement) -> Option<&'static str> {
    match statement {
        Statement::Insert(_) => Some("INSERT"),
        Statement::Update(_) => Some("UPDATE"),
        Statement::Delete(_) => Some("DELETE"),
        Statement::Merge(_) => Some("MERGE"),
        Statement::Truncate(_) => Some("TRUNCATE"),
        Statement::Copy { to: false, .. } => Some("COPY FROM"),
        Statement::CreateTable(_) => Some("CREATE TABLE"),
        Statement::CreateForeignTable(_) => Some("CREATE FOREIGN TABLE"),
        Statement::AlterTable(_) => Some("ALTER TABLE"),
        Statement::Drop { .. } => Some("DROP"),
        Statement::CreateView(_) => Some("CREATE VIEW"),
        Statement::AlterView(_) => Some("ALTER VIEW"),
        Statement::CreateIndex(_) => Some("CREATE INDEX"),
        Statement::AlterIndex { .. } => Some("ALTER INDEX"),
        Statement::RefreshMaterializedView(_) => Some("REFRESH MATERIALIZED VIEW"),
        _ => None,
    }
}

// Data-modifying CTEs are represented as Statements nested in a Query.
// SELECT INTO is a write even though the root is a query.
struct QueryWrites;

impl Visitor for QueryWrites {
    type Break = &'static str;

    fn pre_visit_statement(&mut self, statement: &Statement) -> ControlFlow<Self::Break> {
        match direct_write(statement) {
            Some(kind) => ControlFlow::Break(kind),
            None => ControlFlow::Continue(()),
        }
    }

    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<Self::Break> {
        if select.into.is_some() {
            ControlFlow::Break("SELECT INTO")
        } else {
            ControlFlow::Continue(())
        }
    }
}

pub(super) fn effect(statement: &Statement) -> Effect {
    if let Some(kind) = direct_write(statement) {
        return Effect::Write(kind);
    }
    match statement {
        Statement::Query(query)
        | Statement::Copy {
            to: true,
            source: CopySource::Query(query),
            ..
        } => match query.visit(&mut QueryWrites) {
            ControlFlow::Break(kind) => Effect::Write(kind),
            ControlFlow::Continue(()) => Effect::Read,
        },
        Statement::Copy { to: true, .. } => Effect::Read,
        Statement::Explain {
            analyze,
            options,
            statement,
            ..
        } => match executes_explain(*analyze, options.as_deref().unwrap_or(&[])) {
            Some(true) => effect(statement),
            Some(false) => Effect::Neutral,
            None => Effect::Unknown,
        },
        Statement::StartTransaction { .. }
        | Statement::Commit { .. }
        | Statement::Rollback { .. }
        | Statement::Savepoint { .. }
        | Statement::ReleaseSavepoint { .. }
        | Statement::Set(_) => Effect::Neutral,
        _ => Effect::Unknown,
    }
}

// An ordinary EXPLAIN does not execute its child statement. The parser keeps
// PostgreSQL's parenthesized utility options separate from the ANALYZE flag.
pub(super) fn executes_explain(
    analyze: bool,
    options: &[sqlparser::ast::UtilityOption],
) -> Option<bool> {
    let mut options = options
        .iter()
        .filter(|option| option.name.value.eq_ignore_ascii_case("analyze"));
    let Some(option) = options.next() else {
        return Some(analyze);
    };
    if options.next().is_some() {
        return None;
    }
    match option.arg.as_ref() {
        None => Some(true),
        Some(Expr::Value(value)) => match &value.value {
            Value::Boolean(enabled) => Some(*enabled),
            Value::Number(number, _) => boolean_option(number),
            Value::SingleQuotedString(value) => boolean_option(value),
            _ => None,
        },
        Some(Expr::Identifier(ident)) => boolean_option(&ident.value),
        _ => None,
    }
}

// PostgreSQL's boolean input also accepts unambiguous prefixes and ignores
// surrounding whitespace. In particular, a lone "o" is ambiguous.
fn boolean_option(value: &str) -> Option<bool> {
    let value = value.trim().to_ascii_lowercase();
    if value.is_empty() {
        return None;
    }
    let enabled = ["true", "on", "yes", "1"]
        .iter()
        .any(|word| word.starts_with(&value));
    let disabled = ["false", "off", "no", "0"]
        .iter()
        .any(|word| word.starts_with(&value));
    match (enabled, disabled) {
        (true, false) => Some(true),
        (false, true) => Some(false),
        _ => None,
    }
}
