// boring:reason[110] All predicates must refer to the same UPDATE target and alias scope when combining filter and write evidence.
//! Structural evidence from one UPDATE. A comparison is not proof of concurrency safety.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::ControlFlow;

use sqlparser::ast::{
    Assignment, AssignmentTarget, BinaryOperator, Expr, FunctionArg, FunctionArgExpr,
    FunctionArguments, Ident, InTarget, ObjectName, Query, TableFactor, UnaryOperator, Update,
    Value, Visit, Visitor,
};

use super::{Review, Site};

pub(super) use boring_linter::consts::UPDATE_EVIDENCE_OVERWRITE_RULE as OVERWRITE_RULE;
pub(super) use boring_linter::consts::UPDATE_EVIDENCE_UNGUARDED_RULE as UNGUARDED_RULE;

const FIRST_SLOT: usize = 0;
const ROW: &str = "row";
const OUTER: usize = 0;
const LEVEL: usize = 1;
const SEPARATOR: &str = ", ";
const RIGHT: &str = "right operand";
const LEFT: &str = "left operand";
const ROOT: &str = "root expression";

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
    // boring:reason[24] Deduplicate one SET list before reporting writes shared across operations.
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
        // Retain the innermost expression without cloning the AST.
        expr = inner;
    }
    expr
}

fn row_argument(arg: &FunctionArg) -> Option<&Expr> {
    // Named arguments and wildcard expansion cannot establish positional correspondence.
    let FunctionArg::Unnamed(FunctionArgExpr::Expr(item)) = arg else {
        // Reject the whole row rather than shifting later fields.
        return None;
    };
    Some(item)
}

/// Borrow the original positional fields, including the parser's explicit ROW form.
enum Row<'a> {
    Tuple(&'a [Expr]),
    Explicit(&'a [FunctionArg]),
}

impl<'a> Row<'a> {
    fn len(&self) -> usize {
        // Both representations have already passed expansion checks.
        match self {
            // Parenthesized tuple.
            Self::Tuple(items) => items.len(),
            // Explicit constructor.
            Self::Explicit(args) => args.len(),
        }
    }

    fn field(&self, index: usize) -> Option<&'a Expr> {
        // Read a single slot without materializing the complete row.
        match self {
            // Implicit slots are already expressions.
            Self::Tuple(items) => items.get(index),
            // Strip the positional argument wrapper.
            Self::Explicit(args) => row_argument(args.get(index)?),
        }
    }
}

fn row_items(expr: &Expr) -> Option<Row<'_>> {
    // Unknown expansions invalidate the entire mapping, even before the wildcard.
    match unwrapped(expr) {
        // An implicit tuple has no argument wrappers.
        Expr::Tuple(items) => {
            // Wildcards expand according to the schema, which is unavailable here.
            let fixed = items
                .iter()
                .all(|item| !matches!(item, Expr::Wildcard(_) | Expr::QualifiedWildcard(..)));
            fixed.then_some(Row::Tuple(items))
        }
        // Only an unqualified unquoted ROW constructor has positional semantics.
        Expr::Function(function) => {
            // Exclude schema-qualified functions and quoted user functions.
            let path = &function.name;
            // One component is required for the built-in constructor.
            let [name] = path.0.as_slice() else {
                // No positional evidence for a qualified function.
                return None;
            };
            let id = name.as_ident()?;
            // A quoted name can resolve to a different function.
            if id.quote_style.is_some() || id.value != ROW {
                // Ordinary functions have no known output slots.
                return None;
            }
            // Subqueries have a separate projection scope.
            let FunctionArguments::List(list) = &function.args else {
                // No explicit argument list to pair.
                return None;
            };
            list.args
                .iter()
                .all(|arg| row_argument(arg).is_some())
                .then_some(Row::Explicit(&list.args))
        }
        // A scalar value cannot provide positional evidence.
        _ => None,
    }
}

fn qualifies(target: &TableFactor, prefix: &[Ident]) -> bool {
    // The target of PostgreSQL UPDATE is a named relation.
    let TableFactor::Table { name, alias, .. } = target else {
        // No matching target component can be established.
        return false;
    };
    // An alias hides the original relation name, including from UPDATE ... FROM.
    if let Some(alias) = alias {
        // An alias is a single, unqualified name.
        let visible = &alias.name;
        return matches!(prefix, [id] if id.value == visible.value);
    }
    // A fully named target may be referenced by its table name alone.
    let Some(start) = name.0.len().checked_sub(prefix.len()) else {
        // No matching target component can be established.
        return false;
    };
    prefix
        .iter()
        .zip(&name.0[start..])
        // boring:reason[26] zip pairs the qualifier with the corresponding suffix component.
        .all(|(id, part)| part.as_ident().is_some_and(|other| other.value == id.value))
}

fn column<'e>(target: &TableFactor, expr: &'e Expr) -> Option<&'e str> {
    // Only columns also present on a SET left-hand side can affect a finding.
    match expr {
        // In a valid UPDATE a bare reference to a written column is unambiguous.
        Expr::Identifier(id) => Some(&id.value),
        // Reject a same-named column belonging to a source of UPDATE ... FROM.
        Expr::CompoundIdentifier(parts) => {
            // boring:reason[26] split_last returns the column and the borrowed qualifier slice.
            let (id, prefix) = parts.split_last()?;
            qualifies(target, prefix).then_some(&id.value)
        }
        // Expressions containing columns are not direct column references.
        _ => None,
    }
}

/// Search only for the assigned column in the current UPDATE scope.
struct Reads<'a> {
    target: &'a TableFactor,
    sought: &'a str,
    query_depth: usize,
}

impl Visitor for Reads<'_> {
    type Break = ();

    fn pre_visit_query(&mut self, _: &Query) -> ControlFlow<()> {
        self.query_depth += LEVEL;
        ControlFlow::Continue(())
    }

    fn post_visit_query(&mut self, _: &Query) -> ControlFlow<()> {
        self.query_depth -= LEVEL;
        ControlFlow::Continue(())
    }

    fn pre_visit_expr(&mut self, expr: &Expr) -> ControlFlow<()> {
        // A nested query can rebind even an identical alias.
        if self.query_depth == OUTER && column(self.target, expr) == Some(self.sought) {
            // A single outer read proves the self-dependency.
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    }
}

fn reads(target: &TableFactor, expr: &Expr, sought: &str) -> bool {
    expr.visit(&mut Reads {
        target,
        sought,
        query_depth: OUTER,
    })
    .is_break()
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
            // A signed column reference still depends on the row.
            matches!(unwrapped(expr), Expr::Value(value) if matches!(value.value, Value::Number(..)))
        }
        // Other expressions may themselves read the target row.
        _ => false,
    }
}

/// Differentiate range checks, old-value equality and changed revision evidence.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Guard<'a> {
    Compared(&'a str),
    Equal(&'a str),
    Changed(&'a str),
}

/// A candidate column and the independent value constraining it.
struct Bound<'a> {
    operand: &'a Expr,
    value: &'a Expr,
}

fn operands<'a>(left: &'a Expr, right: &'a Expr, null_safe: bool) -> Option<Bound<'a>> {
    let accepts = |value| {
        // Explicit NULL is meaningful only for null-safe comparisons.
        bound(value)
            || null_safe && matches!(unwrapped(value), Expr::Value(v) if v.value == Value::Null)
    };
    // Prefer the conventional column-on-left form.
    if accepts(right) {
        // Keep the exact expression to detect a reused filter value.
        return Some(Bound {
            operand: left,
            value: right,
        });
    }
    accepts(left).then_some(Bound {
        operand: right,
        value: left,
    })
}

fn equalities<'a>(
    left: &'a Expr,
    right: &'a Expr,
    null_safe: bool,
    emit: &mut impl FnMut(&'a Expr, Option<&'a Expr>),
) {
    let mut pair = |a, b| {
        // A join or self-comparison supplies no independent expectation.
        if let Some(binding) = operands(a, b, null_safe) {
            // Stream only established constraints into the predicate.
            emit(binding.operand, Some(binding.value));
        }
    };
    // A scalar comparison contributes at most one constraint.
    let Some(fields) = row_items(left) else {
        // This also rejects unmatched row shapes through the column check.
        return pair(left, right);
    };
    // A positional equality needs two complete rows with the same arity.
    let Some(values) = row_items(right).filter(|row| row.len() == fields.len()) else {
        // No slot can be inferred from an unmatched row.
        return;
    };
    // Corresponding positions can each use a different operand order.
    for index in FIRST_SLOT..fields.len() {
        // Each row was validated before any check was emitted.
        pair(
            fields.field(index).expect(LEFT),
            values.field(index).expect(RIGHT),
        );
    }
    // boring:reason[51] The callback borrows the sink mutably until the last field is emitted.
}

fn comparisons<'a>(expr: &'a Expr, emit: &mut impl FnMut(&'a Expr, Option<&'a Expr>)) {
    use BinaryOperator::{Eq, Gt, GtEq, Lt, LtEq, NotEq};
    // Return an expected old value only for an equality check.
    let operand = match expr {
        // Explicit NULL is an expected previous value only for null-safe equality.
        Expr::IsNotDistinctFrom(left, right) => return equalities(left, right, true, emit),
        // Ordinary equality needs a non-null operand.
        Expr::BinaryOp {
            left,
            op: Eq,
            right,
        } => return equalities(left, right, false, emit),
        // Ordering of rows is lexicographic and gives no per-field bound.
        Expr::BinaryOp {
            left,
            op: NotEq | Gt | GtEq | Lt | LtEq,
            right,
        }
        | Expr::IsDistinctFrom(left, right) => {
            // Inequality contributes a comparison without an expected value.
            operands(left, right, false).map(|binding| binding.operand)
        }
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
    // Range checks never identify one expected previous value.
    if let Some(item) = operand {
        // Emit no equality evidence.
        emit(item, None);
    }
}

fn predicate<'a>(
    target: &TableFactor,
    values: &BTreeMap<&str, &Expr>,
    expr: &'a Expr,
) -> BTreeSet<Guard<'a>> {
    // boring:reason[24] Keep only distinct facts on columns written by this UPDATE for set intersections.
    let mut checks = BTreeSet::new();
    comparisons(expr, &mut |operand, expected| {
        // Ignore comparison operands belonging to another relation or an unchanged column.
        let Some(name) =
            column(target, unwrapped(operand)).filter(|name| values.contains_key(name))
        else {
            // A joined source cannot guard a target update.
            return;
        };
        checks.insert(Guard::Compared(name));
        // A range alone cannot identify an expected old value.
        let Some(expected) = expected else {
            // Preserve only the comparison fact.
            return;
        };
        checks.insert(Guard::Equal(name));
        // Reassigning a lookup key cannot protect another field.
        if unwrapped(values[name]) != unwrapped(expected) {
            // A changing checked field can serve as a revision.
            checks.insert(Guard::Changed(name));
        }
    });
    checks
    // boring:reason[51] A tuple comparison can contribute facts until its last slot.
}

/// Post-order traversal avoids recursion on long boolean chains.
enum Step<'a> {
    Visit(&'a Expr),
    Union,
    Intersection,
}

fn guards<'a>(
    target: &TableFactor,
    values: &BTreeMap<&str, &Expr>,
    expr: &'a Expr,
) -> BTreeSet<Guard<'a>> {
    use BinaryOperator::{And, Or};
    // boring:reason[24] Pending nodes are bounded by expression depth and replace recursive call frames.
    let mut pending = vec![Step::Visit(expr)];
    // boring:reason[24] Retain each left result only until its right subtree completes.
    let mut results = Vec::new();
    // Each binary node schedules exactly one merge after its operands.
    while let Some(step) = pending.pop() {
        // boring:reason[25] The frame discriminant selects a descent or a completed merge.
        match step {
            // Only top-level boolean connectives compose required guards.
            Step::Visit(node) => {
                // boring:reason[25] The operator determines whether either branch can bypass a guard.
                match unwrapped(node) {
                    // Both conjuncts must hold.
                    Expr::BinaryOp {
                        left,
                        op: And,
                        right,
                    } => pending.extend([Step::Union, Step::Visit(right), Step::Visit(left)]),
                    // Alternatives prove only their common facts.
                    Expr::BinaryOp {
                        left,
                        op: Or,
                        right,
                    } => {
                        // Evaluate the left branch first on the LIFO stack.
                        pending.extend([Step::Intersection, Step::Visit(right), Step::Visit(left)])
                    }
                    // Treat all other expressions as indivisible predicates.
                    leaf => results.push(predicate(target, values, leaf)),
                }
            }
            // Reuse the left accumulator for each conjunction.
            Step::Union => {
                // Both operands have finished.
                let right = results.pop().expect(RIGHT);
                results.last_mut().expect(LEFT).extend(right);
            }
            // Discard checks missing from either alternative.
            Step::Intersection => {
                // Keep just the intersection without another allocation.
                let right = results.pop().expect(RIGHT);
                results
                    .last_mut()
                    .expect(LEFT)
                    .retain(|check| right.contains(check));
            }
        }
    }
    results.pop().expect(ROOT)
    // boring:reason[51] Nested merges mutate both stacks until the root result is complete.
}

/// A positional assignment whose source expression is known.
struct Change<'a> {
    id: &'a Ident,
    expr: &'a Expr,
}

fn assignments(assignment: &Assignment) -> impl Iterator<Item = Change<'_>> {
    let columns = targets(assignment);
    let row = row_items(&assignment.value);
    columns.iter().enumerate().filter_map(move |entry| {
        // Scalar assignments may store an entire composite value.
        let expr = match &assignment.target {
            // Never split a scalar target into fields.
            AssignmentTarget::ColumnName(_) => &assignment.value,
            // Require one source field per target before matching any slot.
            AssignmentTarget::Tuple(_) => row
                .as_ref()
                .filter(|items| items.len() == columns.len())?
                .field(entry.0)?,
        };
        Some(Change {
            id: target_column(entry.1)?,
            expr,
        })
    })
}

/// Group diagnostics by rule while preserving SET order.
#[derive(Default)]
struct Unchecked {
    parameters: Vec<String>,
    calculations: Vec<String>,
}

fn unchecked(update: &Update, review_calculations: bool) -> Unchecked {
    let table = &update.table;
    let target = &table.relation;
    let changes = || {
        // Reuse the exact same self-assignment filter in both passes.
        update
            .assignments
            .iter()
            .flat_map(assignments)
            .filter(|Change { id, expr }| {
                // Writing back the same column supplies no revision evidence.
                column(target, unwrapped(expr)) != Some(id.value.as_str())
            })
    };
    // boring:reason[24] Index one expression per written column for repeated predicate lookups.
    let values: BTreeMap<_, _> = changes()
        // boring:reason[26] BTreeMap collection consumes key-value pairs.
        .map(|Change { id, expr }| (id.value.as_str(), expr))
        .collect();
    let guarded = update
        .selection
        .as_ref()
        .map(|expr| guards(target, &values, expr))
        .unwrap_or_default();
    let revision = guarded.iter().any(|g| matches!(g, Guard::Changed(_)));
    let mut result = Unchecked::default();
    // Iterate the borrowed SET list again rather than allocating a second change list.
    for Change { id, expr } in changes() {
        // Every calculation reads the original row.
        let name = id.value.as_str();
        // boring:reason[25] Direct parameter writes need equality unless a checked revision changes.
        if matches!(unwrapped(expr),Expr::Value(v) if matches!(v.value,Value::Placeholder(_))) {
            // boring:reason[25] A check of the assigned column itself is sufficient.
            if !revision && !guarded.contains(&Guard::Equal(name)) {
                // Keep source order for the grouped warning.
                result.parameters.push(id.to_string());
            }
        // boring:reason[25] A range on a different column cannot bound this calculation.
        } else if review_calculations
            && !guarded.contains(&Guard::Compared(name))
            && reads(target, expr, name)
        {
            // Only target self-dependencies require a calculation decision.
            result.calculations.push(id.to_string());
        }
    }
    result
    // boring:reason[51] Both output lists can receive evidence through the last assignment.
}

impl<'a> Review<'a, '_> {
    pub(super) fn update_evidence(&mut self, site: &Site<'a, '_>, update: &Update) {
        let Unchecked {
            parameters,
            calculations,
        } = unchecked(update, self.enabled(UNGUARDED_RULE));
        let at = super::actions::keyword(&update.update_token);
        // Keep the SQL position even for multiple updates in one SQLx argument.
        if !parameters.is_empty() {
            // List only unchecked parameter assignments.
            self.report(site, at.line as usize, OVERWRITE_RULE, format!(
                "UPDATE at SQL line {}, column {} assigns parameters to {} without a required WHERE equality check on a changed column.",
                at.line, at.column, parameters.join(SEPARATOR)
            ));
        }
        // Group columns by action so a local reason covers exactly this UPDATE.
        if !calculations.is_empty() {
            // Keep calculation findings independent of parameter findings.
            self.report(site, at.line as usize, UNGUARDED_RULE, format!(
                "UPDATE at SQL line {}, column {} reads and recalculates {} without a required WHERE comparison on the same column.",
                at.line, at.column, calculations.join(SEPARATOR)
            ));
        }
    }
}

#[cfg(test)]
mod test_support_for_unchecked;

#[cfg(test)]
mod tests_for_targets;

#[cfg(test)]
mod tests_for_target_column;

#[cfg(test)]
mod tests_for_unwrapped;

#[cfg(test)]
mod tests_for_row_argument;

#[cfg(test)]
mod tests_for_len;

#[cfg(test)]
mod tests_for_field;

#[cfg(test)]
mod tests_for_row_items;

#[cfg(test)]
mod tests_for_qualifies;

#[cfg(test)]
mod tests_for_column;

#[cfg(test)]
mod tests_for_pre_visit_query;

#[cfg(test)]
mod tests_for_post_visit_query;

#[cfg(test)]
mod tests_for_pre_visit_expr;

#[cfg(test)]
mod tests_for_reads;

#[cfg(test)]
mod tests_for_bound;

#[cfg(test)]
mod tests_for_operands;

#[cfg(test)]
mod tests_for_equalities;

#[cfg(test)]
mod tests_for_comparisons;

#[cfg(test)]
mod tests_for_predicate;

#[cfg(test)]
mod tests_for_guards;

#[cfg(test)]
mod tests_for_assignments;

#[cfg(test)]
mod tests_for_unchecked;

#[cfg(test)]
mod tests_for_written_columns;

#[cfg(test)]
mod tests_for_update_evidence;
