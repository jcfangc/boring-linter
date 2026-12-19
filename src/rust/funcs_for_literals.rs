use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, Lit, UnOp};

use crate::Diagnostic;
use crate::general::funcs_for_literals::literal_diagnostic;

pub fn review_literals<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
    let file = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        findings: Vec::new(),
    };
    scan.visit_file(&file);
    Ok(scan.findings)
}

struct Scan<'a> {
    path: &'a Path,
    findings: Vec<Diagnostic<'a>>,
}

impl Scan<'_> {
    fn report(&mut self, kind: &str, line: usize) {
        self.findings.push(literal_diagnostic(
            self.path,
            "RUST_MAGIC_LITERAL",
            line,
            kind,
        ));
    }
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {}
    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        if item.ident == "_" {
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
        if matches!(node.op, UnOp::Neg(_))
            && let Expr::Lit(literal) = node.expr.as_ref()
            && matches!(literal.lit, Lit::Int(_) | Lit::Float(_))
        {
            self.report("numeric", node.op.span().start().line);
        } else {
            visit::visit_expr_unary(self, node);
        }
    }

    fn visit_lit(&mut self, literal: &'ast Lit) {
        let kind = match literal {
            Lit::Int(_) | Lit::Float(_) | Lit::Byte(_) => "numeric",
            Lit::Str(_) | Lit::ByteStr(_) | Lit::CStr(_) => "string",
            Lit::Char(_) => "character",
            _ => return,
        };
        self.report(kind, literal.span().start().line);
    }
}
