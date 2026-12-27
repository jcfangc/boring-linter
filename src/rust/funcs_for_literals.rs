//! theme: literals
//! Visit Rust expressions and patterns while excluding named constant definitions and discriminants.

use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, Lit, UnOp};

use crate::Diagnostic;
use crate::general::funcs_for_literals::literal_diagnostic;

const CODE: &str = "RUST_MAGIC_LITERAL";
const NUMERIC: &str = "numeric";
const STRING: &str = "string";
const CHARACTER: &str = "character";
const ANONYMOUS: &str = "_";

pub fn review_literals<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
    let file = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        // boring:reason[24] Keep one report per literal until the caller receives the complete file result.
        findings: Vec::new(),
    };
    scan.visit_file(&file);
    Ok(scan.findings)
    // boring:reason[51] Each visited item can append reports until the file traversal ends.
}

// Attach every report to the same borrowed source path.
struct Scan<'a> {
    path: &'a Path,
    findings: Vec<Diagnostic<'a>>,
}

impl Scan<'_> {
    fn report(&mut self, kind: &str, line: usize) {
        self.findings
            .push(literal_diagnostic(self.path, CODE, line, kind));
    }
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {}
    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        // An underscore cannot serve as a reusable name.
        if item.ident == ANONYMOUS {
            // Review its initializer as ordinary logic.
            visit::visit_item_const(self, item);
        }
    }
    fn visit_item_static(&mut self, _: &'ast syn::ItemStatic) {}
    fn visit_impl_item_const(&mut self, _: &'ast syn::ImplItemConst) {}
    fn visit_trait_item_const(&mut self, _: &'ast syn::TraitItemConst) {}

    fn visit_variant(&mut self, variant: &'ast syn::Variant) {
        // The discriminant already has the variant's name. Field syntax still participates.
        self.visit_fields(&variant.fields);
    }

    fn visit_expr_unary(&mut self, node: &'ast syn::ExprUnary) {
        // Treat the sign as part of a directly negated number.
        if matches!(node.op, UnOp::Neg(_))
            && let Expr::Lit(literal) = node.expr.as_ref()
            && matches!(literal.lit, Lit::Int(_) | Lit::Float(_))
        {
            // Point to the operator even when the digits start on the next line.
            self.report(NUMERIC, node.op.span().start().line);
        // Other operands may contain multiple independent literals.
        } else {
            // Descend normally to avoid hiding nested arguments.
            visit::visit_expr_unary(self, node);
        }
    }

    fn visit_lit(&mut self, literal: &'ast Lit) {
        // Classify by token kind without interpreting literal contents.
        let kind = match literal {
            // A byte denotes a numeric value.
            Lit::Int(_) | Lit::Float(_) | Lit::Byte(_) => NUMERIC,
            // All string encodings require a name.
            Lit::Str(_) | Lit::ByteStr(_) | Lit::CStr(_) => STRING,
            // Keep scalar characters distinct from strings.
            Lit::Char(_) => CHARACTER,
            // Booleans and opaque tokens are outside this policy.
            _ => return,
        };
        self.report(kind, literal.span().start().line);
    }
}
#[cfg(test)]
mod test_support_for_review_literals;
#[cfg(test)]
mod tests_for_report;
#[cfg(test)]
mod tests_for_review_literals;
#[cfg(test)]
mod tests_for_visit_attribute;
#[cfg(test)]
mod tests_for_visit_expr_unary;
#[cfg(test)]
mod tests_for_visit_impl_item_const;
#[cfg(test)]
mod tests_for_visit_item_const;
#[cfg(test)]
mod tests_for_visit_item_static;
#[cfg(test)]
mod tests_for_visit_lit;
#[cfg(test)]
mod tests_for_visit_trait_item_const;
#[cfg(test)]
mod tests_for_visit_variant;
