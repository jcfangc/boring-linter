//! Review field access that crosses the boundary of another field.

use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Block, Expr, ExprField, Member, Stmt, UnOp};

use crate::{Diagnostic, Severity, general::LineReasons};

const RULE: u16 = 78;

pub fn review_field_access<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
    let syntax = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        reasons: LineReasons::new(source, super::line_comments(source).map(|(line, _)| line)),
        findings: Vec::new(),
    };
    scan.visit_file(&syntax);
    Ok(scan.findings)
}

// Direct projections and reference syntax can reach into the original field.
// Calls and other computations produce a new expression boundary.
fn projected_field(mut expression: &Expr) -> Option<&ExprField> {
    loop {
        expression = match expression {
            Expr::Field(field) => return Some(field),
            Expr::Paren(paren) => &paren.expr,
            Expr::Group(group) => &group.expr,
            Expr::Reference(reference) => &reference.expr,
            Expr::RawAddr(address) => &address.expr,
            Expr::Unary(unary) if matches!(unary.op, UnOp::Deref(_)) => &unary.expr,
            Expr::Index(index) => &index.expr,
            Expr::Try(attempt) => &attempt.expr,
            Expr::Block(block) => single_tail(&block.block)?,
            Expr::Unsafe(block) => single_tail(&block.block)?,
            Expr::Const(block) => single_tail(&block.block)?,
            _ => return None,
        };
    }
}

fn single_tail(block: &Block) -> Option<&Expr> {
    match block.stmts.as_slice() {
        [Stmt::Expr(expression, None)] => Some(expression),
        _ => None,
    }
}

fn member_name(member: &Member) -> String {
    match member {
        Member::Named(name) => name.to_string(),
        Member::Unnamed(index) => index.index.to_string(),
    }
}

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
            let line = field.member.span().start().line;
            let start = field.span().start().line;
            if !self.reasons.contains(line, RULE) && !self.reasons.contains(start, RULE) {
                self.findings.push(Diagnostic {
                    rule: "RUST_NESTED_FIELD_ACCESS",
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
