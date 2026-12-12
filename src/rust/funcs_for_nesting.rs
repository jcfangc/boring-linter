use std::path::Path;

use syn::Expr;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use crate::Diagnostic;
use crate::general::funcs_for_nesting::nesting_diagnostic;

pub fn check_nesting<'a>(
    path: &'a Path,
    source: &str,
    limit: usize,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let file = syn::parse_file(source)?;
    let mut scan = Scan {
        depth: 0,
        limit,
        lines: Vec::new(),
    };
    scan.visit_file(&file);
    scan.lines.sort_unstable();
    scan.lines.dedup();
    Ok(scan
        .lines
        .into_iter()
        .map(|line| nesting_diagnostic(path, line, limit))
        .collect())
}

struct Scan {
    depth: usize,
    limit: usize,
    lines: Vec<usize>,
}

impl Scan {
    fn fresh(&mut self, visit: impl FnOnce(&mut Self)) {
        let outer = std::mem::take(&mut self.depth);
        visit(self);
        self.depth = outer;
    }

    fn nested(&mut self, line: usize, visit: impl FnOnce(&mut Self)) {
        if self.depth == self.limit {
            self.lines.push(line);
        }
        self.depth += 1;
        visit(self);
        self.depth -= 1;
    }
}

impl<'ast> Visit<'ast> for Scan {
    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        self.fresh(|scan| visit::visit_item_fn(scan, node));
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        self.fresh(|scan| visit::visit_impl_item_fn(scan, node));
    }

    fn visit_trait_item_fn(&mut self, node: &'ast syn::TraitItemFn) {
        self.fresh(|scan| visit::visit_trait_item_fn(scan, node));
    }

    fn visit_expr_closure(&mut self, node: &'ast syn::ExprClosure) {
        self.fresh(|scan| visit::visit_expr_closure(scan, node));
    }

    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        self.visit_expr(&node.cond);
        self.nested(node.if_token.span.start().line, |scan| {
            scan.visit_block(&node.then_branch)
        });
        if let Some((_, alternative)) = &node.else_branch {
            if let Expr::If(next) = alternative.as_ref() {
                // An else-if adds an alternative to the current decision.
                self.visit_expr_if(next);
            } else {
                self.depth += 1;
                self.visit_expr(alternative);
                self.depth -= 1;
            }
        }
    }

    fn visit_expr(&mut self, node: &'ast Expr) {
        match node {
            Expr::ForLoop(node) => {
                self.visit_expr(&node.expr);
                self.nested(node.for_token.span.start().line, |scan| {
                    scan.visit_block(&node.body)
                });
            }
            Expr::While(node) => {
                self.visit_expr(&node.cond);
                self.nested(node.while_token.span.start().line, |scan| {
                    scan.visit_block(&node.body)
                });
            }
            Expr::Loop(node) => self.nested(node.span().start().line, |scan| {
                scan.visit_block(&node.body)
            }),
            Expr::Match(node) => {
                self.visit_expr(&node.expr);
                self.nested(node.match_token.span.start().line, |scan| {
                    for arm in &node.arms {
                        scan.visit_arm(arm);
                    }
                });
            }
            _ => visit::visit_expr(self, node),
        }
    }
}
