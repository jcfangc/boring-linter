//! theme: nesting
//! Measure nested control flow from Rust syntax and report the first level beyond the requested limit.

use std::path::Path;

use syn::Expr;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use crate::Diagnostic;
use crate::general::funcs_for_nesting::nesting_diagnostics;
const ROOT: usize = 0;
const LEVEL: usize = 1;

pub fn check_nesting<'a>(
    path: &'a Path,
    source: &str,
    limit: usize,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let file = syn::parse_file(source)?;
    let mut scan = Scan {
        depth: ROOT,
        limit,
        // boring:reason[24] Retain only threshold crossings for source-order sorting and line deduplication.
        lines: Vec::new(),
    };
    scan.visit_file(&file);
    Ok(nesting_diagnostics(path, scan.lines, limit))
    // boring:reason[51] All sibling scopes contribute lines before the final report consumes the visitor.
}

// Keep the threshold and candidate lines local to one parsed input.
struct Scan {
    depth: usize,
    limit: usize,
    lines: Vec<usize>,
}

impl Scan {
    // boring:reason[50] Invoke the captured subtree visitor exactly once at the new depth.
    fn fresh(&mut self, visit: impl FnOnce(&mut Self)) {
        let outer = std::mem::take(&mut self.depth);
        visit(self);
        self.depth = outer;
    }

    // boring:reason[50] Consume the one-shot visitor before restoring the parent depth.
    fn nested(&mut self, line: usize, visit: impl FnOnce(&mut Self)) {
        // Report only the first level beyond the threshold.
        if self.depth == self.limit {
            // Deeper descendants on this path do not add separate findings.
            self.lines.push(line);
        }
        self.depth += LEVEL;
        visit(self);
        self.depth -= LEVEL;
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
        self.nested(node.if_token.span().start().line, |scan| {
            // Count the body, not the condition, under the decision.
            scan.visit_block(&node.then_branch)
        });
        // An if without else has no sibling to inspect.
        if let Some(branch) = &node.else_branch {
            // The syntax separates the else token from the alternative expression.
            let alternative = &branch.1;
            // A chained condition shares the outer decision depth.
            if let Expr::If(next) = alternative.as_ref() {
                // An else-if adds an alternative to the current decision.
                self.visit_expr_if(next);
            } else {
                // A block after else still executes under the decision.
                self.depth += LEVEL;
                self.visit_expr(alternative);
                self.depth -= LEVEL;
            }
        }
    }

    fn visit_expr(&mut self, node: &'ast Expr) {
        // Handle branching expressions separately from transparent syntax.
        match node {
            // Evaluate the iterator before entering the loop.
            Expr::ForLoop(node) => {
                // Visit any control flow producing the input.
                self.visit_expr(&node.expr);
                self.nested(node.for_token.span().start().line, |scan| {
                    // Only the loop body increases the active depth.
                    scan.visit_block(&node.body)
                });
            }
            // Evaluate the condition at the enclosing depth.
            Expr::While(node) => {
                // Visit any control flow producing the input.
                self.visit_expr(&node.cond);
                self.nested(node.while_token.span().start().line, |scan| {
                    // Only the loop body increases the active depth.
                    scan.visit_block(&node.body)
                });
            }
            // The loop keyword can follow a label on a different line.
            Expr::Loop(node) => self.nested(node.loop_token.span().start().line, |scan| {
                // Only the loop body increases the active depth.
                scan.visit_block(&node.body)
            }),
            // Evaluate the subject outside the arms.
            Expr::Match(node) => {
                // Visit any control flow producing the input.
                self.visit_expr(&node.expr);
                self.nested(node.match_token.span().start().line, |scan| {
                    // All arms share one match level.
                    for arm in &node.arms {
                        // Include control flow in the guard as well as the body.
                        scan.visit_arm(arm);
                    }
                });
            }
            // Delegate remaining expressions to syn, including if and closure callbacks.
            _ => visit::visit_expr(self, node),
        }
    }
}
#[cfg(test)]
mod test_support_for_check_nesting;
#[cfg(test)]
mod tests_for_check_nesting;
#[cfg(test)]
mod tests_for_fresh;
#[cfg(test)]
mod tests_for_nested;
#[cfg(test)]
mod tests_for_visit_expr;
#[cfg(test)]
mod tests_for_visit_expr_closure;
#[cfg(test)]
mod tests_for_visit_expr_if;
#[cfg(test)]
mod tests_for_visit_impl_item_fn;
#[cfg(test)]
mod tests_for_visit_item_fn;
#[cfg(test)]
mod tests_for_visit_trait_item_fn;
