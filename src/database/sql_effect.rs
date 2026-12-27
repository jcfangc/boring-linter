//! Classify the explicit effect of a parsed PostgreSQL statement.

use sqlparser::ast::{CopySource, Expr, Select, Statement, Value, Visit, Visitor};
use std::ops::ControlFlow;

const INSERT: &str = "INSERT";
const UPDATE: &str = "UPDATE";
const DELETE: &str = "DELETE";
const MERGE: &str = "MERGE";
const TRUNCATE: &str = "TRUNCATE";
const COPY_FROM: &str = "COPY FROM";
const CREATE_TABLE: &str = "CREATE TABLE";
const CREATE_FOREIGN_TABLE: &str = "CREATE FOREIGN TABLE";
const ALTER_TABLE: &str = "ALTER TABLE";
const DROP: &str = "DROP";
const CREATE_VIEW: &str = "CREATE VIEW";
const ALTER_VIEW: &str = "ALTER VIEW";
const CREATE_INDEX: &str = "CREATE INDEX";
const ALTER_INDEX: &str = "ALTER INDEX";
const REFRESH_MATERIALIZED_VIEW: &str = "REFRESH MATERIALIZED VIEW";
const SELECT_INTO: &str = "SELECT INTO";
const ANALYZE: &str = "analyze";
const POSITIVE: [&str; 4] = ["true", "on", "yes", "1"];
const NEGATIVE: [&str; 4] = ["false", "off", "no", "0"];

/// Explicit execution effect, with a stable diagnostic label for writes.
pub(super) enum Effect {
    Read,
    Write(&'static str),
    Neutral,
    Unknown,
}

fn direct_write(statement: &Statement) -> Option<&'static str> {
    // Direct writes do not need a nested query walk.
    match statement {
        // New rows change the destination.
        Statement::Insert(_) => Some(INSERT),
        // Updates may change existing rows.
        Statement::Update(_) => Some(UPDATE),
        // Deletion changes the target even without RETURNING.
        Statement::Delete(_) => Some(DELETE),
        // A merge can insert, update or delete.
        Statement::Merge(_) => Some(MERGE),
        // Truncation clears a relation directly.
        Statement::Truncate(_) => Some(TRUNCATE),
        // Only the import direction writes the table.
        Statement::Copy { to: false, .. } => Some(COPY_FROM),
        // Creating a table changes the catalog even without rows.
        Statement::CreateTable(_) => Some(CREATE_TABLE),
        // The local foreign table definition is persistent.
        Statement::CreateForeignTable(_) => Some(CREATE_FOREIGN_TABLE),
        // Table alterations change the schema.
        Statement::AlterTable(_) => Some(ALTER_TABLE),
        // All explicit DROP variants remove catalog objects.
        Statement::Drop { .. } => Some(DROP),
        // A view definition persists independently of its input.
        Statement::CreateView(_) => Some(CREATE_VIEW),
        // Replacing view metadata is a schema write.
        Statement::AlterView(_) => Some(ALTER_VIEW),
        // Index creation changes physical database structures.
        Statement::CreateIndex(_) => Some(CREATE_INDEX),
        // Index alterations modify catalog state.
        Statement::AlterIndex { .. } => Some(ALTER_INDEX),
        // Refreshing replaces stored query results.
        Statement::RefreshMaterializedView(_) => Some(REFRESH_MATERIALIZED_VIEW),
        // Query wrappers require separate execution checks.
        _ => None,
    }
}

// Data-modifying CTEs are represented as Statements nested in a Query.
// SELECT INTO is a write even though the root is a query.
struct QueryWrites;

impl Visitor for QueryWrites {
    type Break = &'static str;

    fn pre_visit_statement(&mut self, statement: &Statement) -> ControlFlow<Self::Break> {
        // Stop at the first concrete write in a nested statement.
        match direct_write(statement) {
            // A single write is sufficient for the whole query.
            Some(kind) => ControlFlow::Break(kind),
            // Keep looking inside query wrappers.
            None => ControlFlow::Continue(()),
        }
    }

    fn pre_visit_select(&mut self, select: &Select) -> ControlFlow<Self::Break> {
        // INTO materializes a new destination even under a SELECT root.
        if select.into.is_some() {
            // No need to visit the remaining projections.
            ControlFlow::Break(SELECT_INTO)
        } else {
            // Nested expressions may still contain writes.
            ControlFlow::Continue(())
        }
    }
}

pub(super) fn effect(statement: &Statement) -> Effect {
    // Classify direct targets before their input queries.
    if let Some(kind) = direct_write(statement) {
        // Preserve the outer operation label.
        return Effect::Write(kind);
    }
    // Execution depends on the statement wrapper.
    match statement {
        // COPY TO can execute the same writable CTEs as SELECT.
        Statement::Query(query)
        | Statement::Copy {
            to: true,
            source: CopySource::Query(query),
            ..
        } => {
            // Inspect the complete query tree for nested writes.
            match query.visit(&mut QueryWrites) {
                // The visitor found an explicit target.
                ControlFlow::Break(kind) => Effect::Write(kind),
                // No explicit writes were found.
                ControlFlow::Continue(()) => Effect::Read,
            }
        }
        // Exporting a table reads the relation.
        Statement::Copy { to: true, .. } => Effect::Read,
        // Planning without execution does not change rows.
        Statement::Explain {
            analyze,
            options,
            statement,
            ..
        } => {
            // Parenthesized options can explicitly disable ANALYZE.
            match executes_explain(*analyze, options.as_deref().unwrap_or(&[])) {
                // Only an executed plan inherits its child effect.
                Some(true) => effect(statement),
                // Planning alone is neutral.
                Some(false) => Effect::Neutral,
                // An invalid option cannot prove execution.
                None => Effect::Unknown,
            }
        }
        // Transaction and session controls do not directly access a relation.
        Statement::StartTransaction { .. }
        | Statement::Commit { .. }
        | Statement::Rollback { .. }
        | Statement::Savepoint { .. }
        | Statement::ReleaseSavepoint { .. }
        | Statement::Set(_) => Effect::Neutral,
        // Keep unsupported commands distinct from known neutral commands.
        _ => Effect::Unknown,
    }
}

// An ordinary EXPLAIN does not execute its child statement. The parser keeps
// PostgreSQL's parenthesized utility options separate from the ANALYZE flag.
pub(super) fn executes_explain(
    analyze: bool,
    options: &[sqlparser::ast::UtilityOption],
) -> Option<bool> {
    let mut flags = options.iter().filter(|option| {
        // Read only the utility option name, never its formatted argument.
        let name = &option.name;
        name.value.eq_ignore_ascii_case(ANALYZE)
    });
    // The bare EXPLAIN ANALYZE form has a dedicated flag.
    let Some(option) = flags.next() else {
        // Other options alone cannot enable execution.
        return Some(analyze);
    };
    // Duplicate flags leave the intended execution mode unresolved.
    if flags.next().is_some() {
        // Do not silently give precedence to the first occurrence.
        return None;
    }
    // Interpret only literal boolean forms.
    match option.arg.as_ref() {
        // A flag without an argument defaults to enabled.
        None => Some(true),
        // PostgreSQL accepts several literal representations.
        Some(Expr::Value(value)) => {
            // Keep typed booleans distinct from textual forms.
            match &value.value {
                // The parser resolved a boolean keyword.
                Value::Boolean(enabled) => Some(*enabled),
                // Only zero and one are numeric boolean inputs.
                Value::Number(number, _) => boolean_option(number),
                // Quoted values may include whitespace or prefixes.
                Value::SingleQuotedString(value) => boolean_option(value),
                // Null and unsupported literal types do not select a mode.
                _ => None,
            }
        }
        // Unquoted options such as ON may be parsed as identifiers.
        Some(Expr::Identifier(ident)) => boolean_option(&ident.value),
        // Never evaluate arbitrary expressions.
        _ => None,
    }
    // boring:reason[51] The filtered cursor must check for duplicates before interpreting the first option.
}

// PostgreSQL accepts unambiguous boolean prefixes, but a lone o is ambiguous.
fn boolean_option(value: &str) -> Option<bool> {
    let value = value.trim();
    // Match ASCII prefixes without allocating or slicing inside a UTF-8 character.
    let accepts = |word: &&str| {
        // A longer input or invalid byte boundary cannot be a prefix.
        word.get(..value.len())
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(value))
    };
    let enabled = POSITIVE.iter().any(accepts);
    let disabled = NEGATIVE.iter().any(accepts);
    (enabled != disabled).then_some(enabled)
}

#[cfg(test)]
mod test_support_for_effect;

#[cfg(test)]
mod tests_for_boolean_option;

#[cfg(test)]
mod tests_for_direct_write;

#[cfg(test)]
mod tests_for_effect;

#[cfg(test)]
mod tests_for_executes_explain;

#[cfg(test)]
mod tests_for_pre_visit_select;

#[cfg(test)]
mod tests_for_pre_visit_statement;
