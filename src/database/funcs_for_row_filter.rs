//! theme: row_filter
//! Identify missing and explicitly unconditional filters on writes and locking reads.
use sqlparser::ast::{Expr, Value};
const MISSING: &str = "has no WHERE clause";
const UNCONDITIONAL: &str = "uses WHERE TRUE";

// boring:reason[50] The optional predicate is a Copy view of the statement's own WHERE.
pub(super) fn row_filter(selection: Option<&Expr>) -> Result<&Expr, &'static str> {
    let mut expr = selection.ok_or(MISSING)?;
    // Only parentheses are transparent. Leave casts and computed values unresolved.
    while let Expr::Nested(inner) = expr {
        // Descend without allocating or evaluating the predicate.
        expr = inner;
    }
    // An explicit TRUE has the same breadth as an absent filter.
    if matches!(expr, Expr::Value(value) if value.value == Value::Boolean(true)) {
        // Preserve the distinction for the diagnostic.
        return Err(UNCONDITIONAL);
    }
    Ok(expr)
    // boring:reason[51] The innermost expression supplies either the literal check or the returned reference.
}
#[cfg(test)]
mod tests_for_row_filter;
