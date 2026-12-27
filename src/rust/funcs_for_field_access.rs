//! theme: field_access
//! Review field access that crosses the boundary of another field.

use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Block, Expr, ExprField, Member, Stmt, UnOp};

use crate::{Diagnostic, Severity, general::LineReasons};

const CODE: &str = "RUST_NESTED_FIELD_ACCESS";
const RULE: u16 = 78;

pub fn review_field_access<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
    let syntax = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        reasons: LineReasons::new(source, super::line_comments(source).map(|entry| entry.0)),
        // boring:reason[24] The public report stores one finding per unexplained projection chain.
        findings: Vec::new(),
    };
    scan.visit_file(&syntax);
    Ok(scan.findings)
    // boring:reason[51] The visitor owns the report until every expression has been inspected.
}

// Direct projections and reference syntax can reach into the original field.
// Calls and other computations produce a new expression boundary.
fn projected_field(mut expression: &Expr) -> Option<&ExprField> {
    // Peel one transparent expression per step without recursive stack growth.
    loop {
        // boring:reason[25] Each syntax variant selects a different child or terminates the walk.
        expression = match expression {
            // A field establishes the owner boundary.
            Expr::Field(field) => return Some(field),
            // Parentheses only change precedence.
            Expr::Paren(paren) => &paren.expr,
            // Invisible token groups preserve the operand.
            Expr::Group(group) => &group.expr,
            // Borrowing retains the original projection.
            Expr::Reference(reference) => &reference.expr,
            // A raw borrow still refers to the same storage.
            Expr::RawAddr(address) => &address.expr,
            // Only dereference preserves access through a unary operator.
            Expr::Unary(unary) => {
                // Stop before arithmetic negation or logical inversion.
                matches!(unary.op, UnOp::Deref(_)).then_some(unary.expr.as_ref())?
            }
            // Indexing selects a member of the original collection.
            Expr::Index(index) => &index.expr,
            // Success continues through the projected result.
            Expr::Try(attempt) => &attempt.expr,
            // An isolated tail can forward the projection.
            Expr::Block(block) => single_tail(&block.block)?,
            // An unsafe context can also forward a single expression.
            Expr::Unsafe(block) => single_tail(&block.block)?,
            // Inline const evaluation does not hide the tail.
            Expr::Const(block) => single_tail(&block.block)?,
            // Calls and computed values introduce a fresh boundary.
            _ => return None,
        };
    }
}

fn single_tail(block: &Block) -> Option<&Expr> {
    // Require a single value without preceding statements.
    match block.stmts.as_slice() {
        // A tail expression returns its value.
        [Stmt::Expr(expression, None)] => Some(expression),
        // Semicolons and extra statements prevent direct forwarding.
        _ => None,
    }
}

fn member_name(member: &Member) -> String {
    // Keep diagnostic labels close to the source syntax.
    match member {
        // Preserve raw identifiers.
        Member::Named(name) => name.to_string(),
        // Tuple fields use decimal indices.
        Member::Unnamed(index) => index.index.to_string(),
    }
}

// Share the source reason index across all chains in a file.
struct Scan<'a> {
    path: &'a Path,
    reasons: LineReasons,
    findings: Vec<Diagnostic<'a>>,
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_expr_field(&mut self, field: &'ast ExprField) {
        // Report the first crossing in each chain, including when the field
        // is read, borrowed, assigned, or used as a method receiver.
        if let Some(owner) = projected_field(&field.base)
            && projected_field(&owner.base).is_none()
        {
            // Multiline chains allow a reason at the base or the crossing.
            let line = field.member.span().start().line;
            let start = field.span().start().line;
            // Either site justifies this chain.
            if !self.reasons.contains(line, RULE) && !self.reasons.contains(start, RULE) {
                // Identify both members so the owner can expose an operation.
                self.findings.push(Diagnostic {
                    rule: CODE,
                    path: self.path,
                    line,
                    severity: Severity::Review,
                    cause: format!(
                        "Field {} is accessed through field {}.",
                        member_name(&field.member),
                        member_name(&owner.member)
                    ),
                    remedy: crate::rule_requirements::requirements(RULE),
                    exemption_reason: None,
                });
            }
        }
        visit::visit_expr_field(self, field);
    }
}
#[cfg(test)]
mod test_support_for_review_field_access;
#[cfg(test)]
mod tests_for_member_name;
#[cfg(test)]
mod tests_for_projected_field;
#[cfg(test)]
mod tests_for_review_field_access;
#[cfg(test)]
mod tests_for_single_tail;
#[cfg(test)]
mod tests_for_visit_expr_field;
