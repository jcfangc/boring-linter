//! Structural evidence from one UPDATE. A comparison is not proof of concurrency safety.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::ControlFlow;

use sqlparser::ast::{
    Assignment, AssignmentTarget, BinaryOperator, Expr, FunctionArg, FunctionArgExpr,
    FunctionArguments, Ident, InTarget, ObjectName, Query, TableFactor, UnaryOperator, Update,
    Value, Visit, Visitor,
};

use super::{Review, Site};

pub(super) const OVERWRITE_RULE: u16 = 88;
pub(super) const UNGUARDED_RULE: u16 = 89;

fn targets(assignment: &Assignment) -> &[ObjectName] {
    // Keep a tuple's original order for pairing with its values.
    match &assignment.target {
        // A scalar expression belongs to exactly one column.
        AssignmentTarget::ColumnName(column) => std::slice::from_ref(column),
        // A tuple can have a different access pattern at each position.
        AssignmentTarget::Tuple(columns) => columns,
    }
}

fn target_column(name: &ObjectName) -> Option<&Ident> {
    // PostgreSQL SET permits composite fields after the column, not a table prefix.
    name.0.first()?.as_ident()
}

pub(super) fn written_columns(assignments: &[Assignment]) -> BTreeSet<String> {
    assignments
        .iter()
        .flat_map(targets)
        .filter_map(target_column)
        .map(|column| column.value.clone())
        .collect()
}

fn unwrapped(mut expr: &Expr) -> &Expr {
    // Parentheses and explicit type annotations preserve the source of a value.
    while let Expr::Nested(inner) | Expr::Cast { expr: inner, .. } = expr {
        expr = inner;
    }
    expr
}

fn row_argument(arg: &FunctionArg) -> Option<&Expr> {
    // Named arguments and wildcard expansion cannot establish positional correspondence.
    let FunctionArg::Unnamed(FunctionArgExpr::Expr(item)) = arg else {
        return None;
    };
    Some(item)
}

fn row_items(expr: &Expr) -> Option<Vec<&Expr>> {
    let value = unwrapped(expr);
    // An implicit row exposes its fields directly.
    if let Expr::Tuple(items) = value {
        // An unknown expansion can shift every following field.
        if items
            .iter()
            .any(|item| matches!(item, Expr::Wildcard(_) | Expr::QualifiedWildcard(..)))
        {
            return None;
        }
        return Some(items.iter().collect());
    }
    // The parser represents an explicit ROW constructor as a function call.
    if let Expr::Function(function) = value
        && let [name] = function.name.0.as_slice()
        && name
            .as_ident()
            .is_some_and(|id| id.quote_style.is_none() && id.value == "row")
        && let FunctionArguments::List(list) = &function.args
    {
        // An unknown slot must not shift the positions of later values.
        return list.args.iter().map(row_argument).collect();
    }
    None
}

fn qualifies(target: &TableFactor, prefix: &[Ident]) -> bool {
    // The target of PostgreSQL UPDATE is a named relation.
    let TableFactor::Table { name, alias, .. } = target else {
        return false;
    };
    // An alias hides the original relation name, including from UPDATE ... FROM.
    if let Some(alias) = alias {
        return matches!(prefix, [id] if id.value == alias.name.value);
    }
    // A fully named target may be referenced by its table name alone.
    let Some(start) = name.0.len().checked_sub(prefix.len()) else {
        return false;
    };
    prefix
        .iter()
        .zip(&name.0[start..])
        .all(|(id, part)| part.as_ident().is_some_and(|other| other.value == id.value))
}

fn column<'e>(target: &TableFactor, expr: &'e Expr) -> Option<&'e str> {
    // Only columns also present on a SET left-hand side can affect a finding.
    match expr {
        // In a valid UPDATE a bare reference to a written column is unambiguous.
        Expr::Identifier(id) => Some(&id.value),
        // Reject a same-named column belonging to a source of UPDATE ... FROM.
        Expr::CompoundIdentifier(parts) => {
            let (id, prefix) = parts.split_last()?;
            qualifies(target, prefix).then_some(&id.value)
        }
        // Expressions containing columns are not direct column references.
        _ => None,
    }
}

struct Reads<'a> {
    target: &'a TableFactor,
    columns: BTreeSet<String>,
    query_depth: usize,
}

impl Visitor for Reads<'_> {
    type Break = ();

    fn pre_visit_query(&mut self, _: &Query) -> ControlFlow<()> {
        self.query_depth += 1;
        ControlFlow::Continue(())
    }

    fn post_visit_query(&mut self, _: &Query) -> ControlFlow<()> {
        self.query_depth -= 1;
        ControlFlow::Continue(())
    }

    fn pre_visit_expr(&mut self, expr: &Expr) -> ControlFlow<()> {
        // A nested query can rebind even an identical alias.
        if self.query_depth == 0
            && let Some(name) = column(self.target, expr)
        {
            self.columns.insert(name.to_owned());
        }
        ControlFlow::Continue(())
    }
}

fn reads(target: &TableFactor, expr: &Expr) -> BTreeSet<String> {
    let mut reads = Reads {
        target,
        columns: BTreeSet::new(),
        query_depth: 0,
    };
    let _ = expr.visit(&mut reads);
    reads.columns
}

fn bound(expr: &Expr) -> bool {
    // Recognize independent parameters and literals without interpreting arbitrary SQL.
    match unwrapped(expr) {
        // Ordinary comparisons to NULL do not establish a bound.
        Expr::Value(value) => value.value != Value::Null,
        // PostgreSQL date and time literals can carry an explicit type.
        Expr::TypedString(_) => true,
        // PostgreSQL parses the sign separately from a numeric literal.
        Expr::UnaryOp {
            op: UnaryOperator::Minus | UnaryOperator::Plus,
            expr,
        } => {
            matches!(unwrapped(expr), Expr::Value(value) if matches!(value.value, Value::Number(..)))
        }
        // Other expressions may themselves read the target row.
        _ => false,
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Guard<'a> {
    Compared(&'a str),
    Equal(&'a str),
    Changed(&'a str),
}

fn operands<'a>(left: &'a Expr, right: &'a Expr, null_safe: bool) -> Option<(&'a Expr, &'a Expr)> {
    let accepts = |value| {
        bound(value)
            || null_safe && matches!(unwrapped(value), Expr::Value(v) if v.value == Value::Null)
    };
    // Accept either operand order but never a self-comparison or join alone.
    if accepts(right) {
        return Some((left, right));
    }
    accepts(left).then_some((right, left))
}

fn equalities<'a>(
    left: &'a Expr,
    right: &'a Expr,
    null_safe: bool,
) -> Vec<(&'a Expr, Option<&'a Expr>)> {
    let pair = |(a, b)| operands(a, b, null_safe).map(|(column, value)| (column, Some(value)));
    // Equality of rows requires equality of each position, including reversed operands.
    if let Some(fields) = row_items(left) {
        let values = row_items(right).unwrap_or_default();
        // Unknown row shapes cannot establish field correspondence.
        if fields.len() != values.len() {
            return Vec::new();
        }
        return fields.into_iter().zip(values).filter_map(pair).collect();
    }
    pair((left, right)).into_iter().collect()
}

fn comparisons(expr: &Expr) -> Vec<(&Expr, Option<&Expr>)> {
    use BinaryOperator::{Eq, Gt, GtEq, Lt, LtEq, NotEq};
    // Return an expected old value only for an equality check.
    let operand = match expr {
        // Explicit NULL is an expected previous value only for null-safe equality.
        Expr::IsNotDistinctFrom(left, right) => return equalities(left, right, true),
        // Ordinary equality needs a non-null operand.
        Expr::BinaryOp {
            left,
            op: Eq,
            right,
        } => return equalities(left, right, false),
        // Ordering of rows is lexicographic and gives no per-field bound.
        Expr::BinaryOp {
            left,
            op: NotEq | Gt | GtEq | Lt | LtEq,
            right,
        }
        | Expr::IsDistinctFrom(left, right) => operands(left, right, false).map(|(col, _)| col),
        // Both endpoints of a range must be independent of the target.
        Expr::Between {
            expr, low, high, ..
        } => (bound(low) && bound(high)).then_some(expr.as_ref()),
        // A query has its own WHERE and may bind unrelated columns.
        Expr::In {
            expr,
            target: InTarget::List(items),
            ..
        } => (!items.is_empty() && items.iter().all(bound)).then_some(expr.as_ref()),
        // Do not collect column mentions from arbitrary boolean expressions.
        _ => None,
    };
    operand.map(|item| (item, None)).into_iter().collect()
}

fn predicate<'a>(
    target: &TableFactor,
    values: &BTreeMap<&str, &Expr>,
    expr: &'a Expr,
) -> BTreeSet<Guard<'a>> {
    let mut checks = BTreeSet::new();
    // Only comparisons on a column that actually participates in SET matter.
    for (operand, expected) in comparisons(expr) {
        // Check each field's qualifier in this UPDATE's scope.
        let Some(name) =
            column(target, unwrapped(operand)).filter(|name| values.contains_key(name))
        else {
            continue;
        };
        checks.insert(Guard::Compared(name));
        // A range alone cannot identify an expected old value.
        let Some(expected) = expected else {
            continue;
        };
        checks.insert(Guard::Equal(name));
        // Reassigning a key to its filter value cannot protect another column.
        if unwrapped(values[name]) != unwrapped(expected) {
            checks.insert(Guard::Changed(name));
        }
    }
    checks
}

fn guards<'a>(
    target: &TableFactor,
    values: &BTreeMap<&str, &Expr>,
    expr: &'a Expr,
) -> BTreeSet<Guard<'a>> {
    use BinaryOperator::{And, Or};
    let mut pending = vec![(expr, false)];
    let mut results = Vec::new();
    // Long chains of AND or OR must not add a Rust call frame per comparison.
    while let Some((expr, visited)) = pending.pop() {
        let expr = unwrapped(expr);
        // Only AND and OR combine checks in the enclosing WHERE scope.
        let Expr::BinaryOp {
            left,
            op: op @ (And | Or),
            right,
        } = expr
        else {
            results.push(predicate(target, values, expr));
            continue;
        };
        // Evaluate the children before merging their sets at this operator.
        if !visited {
            pending.extend([
                (expr, true),
                (right.as_ref(), false),
                (left.as_ref(), false),
            ]);
            continue;
        }
        let right = results.pop().expect("right operand");
        let left = results.last_mut().expect("left operand");
        // Either alternative can bypass a comparison unique to its sibling.
        if *op == Or {
            left.retain(|check| right.contains(check));
        } else {
            // Each conjunct contributes independent constraints.
            left.extend(right);
        }
    }
    results.pop().expect("root expression")
}

fn assignments(assignment: &Assignment) -> impl Iterator<Item = (&Ident, &Expr)> {
    let columns = targets(assignment);
    // A tuple may itself be the value of a single composite column.
    let values = match &assignment.target {
        // Preserve one expression for a scalar assignment.
        AssignmentTarget::ColumnName(_) => vec![&assignment.value],
        // Require a field for each assigned column before pairing them.
        AssignmentTarget::Tuple(_) => row_items(&assignment.value)
            .filter(|items| items.len() == columns.len())
            .unwrap_or_default(),
    };
    columns
        .iter()
        .zip(values)
        .filter_map(|(name, expr)| Some((target_column(name)?, expr)))
}

fn unchecked(update: &Update, review_calculations: bool) -> (Vec<String>, Vec<String>) {
    let target = &update.table.relation;
    // A direct self-assignment is neither a calculation nor a changing revision.
    let changes: Vec<_> = update
        .assignments
        .iter()
        .flat_map(assignments)
        .filter(|(id, expr)| column(target, unwrapped(expr)) != Some(id.value.as_str()))
        .collect();
    let values: BTreeMap<_, _> = changes
        .iter()
        .map(|&(id, expr)| (id.value.as_str(), expr))
        .collect();
    let guarded = update
        .selection
        .as_ref()
        .map(|expr| guards(target, &values, expr))
        .unwrap_or_default();
    let mut parameters = Vec::new();
    let mut calculations = Vec::new();
    // Each right-hand side reads the old row independently.
    for (id, expr) in changes {
        let name = id.value.as_str();
        // External values and calculations have different evidence requirements.
        if matches!(unwrapped(expr), Expr::Value(v) if matches!(v.value, Value::Placeholder(_)))
            && !guarded.contains(&Guard::Equal(name))
        {
            parameters.push(id.to_string());
        } else if review_calculations
            && !guarded.contains(&Guard::Compared(name))
            && reads(target, expr).contains(name)
        {
            // Checking a sibling column cannot bound this calculation.
            calculations.push(id.to_string());
        }
    }
    // A checked column changed alongside the parameters can act as a revision.
    if guarded.iter().any(|g| matches!(g, Guard::Changed(_))) {
        parameters.clear();
    }
    (parameters, calculations)
}

impl<'a> Review<'a, '_> {
    pub(super) fn update_evidence(&mut self, site: &Site<'a, '_>, update: &Update) {
        let (parameters, calculations) = unchecked(update, self.enabled(UNGUARDED_RULE));
        let at = update.update_token.0.span.start;
        // Keep the SQL position even for multiple updates in one SQLx argument.
        if !parameters.is_empty() {
            self.report(site, at.line as usize, OVERWRITE_RULE, format!(
                "UPDATE at SQL line {}, column {} assigns parameters to {} without a required WHERE equality check on a changed column.",
                at.line, at.column, parameters.join(", ")
            ));
        }
        // Group columns by action so a local reason covers exactly this UPDATE.
        if !calculations.is_empty() {
            self.report(site, at.line as usize, UNGUARDED_RULE, format!(
                "UPDATE at SQL line {}, column {} reads and recalculates {} without a required WHERE comparison on the same column.",
                at.line, at.column, calculations.join(", ")
            ));
        }
    }
}
