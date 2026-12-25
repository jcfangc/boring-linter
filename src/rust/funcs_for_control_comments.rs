//! Locate Rust control flow in parsed expressions and match arms.

use std::path::Path;
use syn::Expr;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use super::line_comments;
use crate::Diagnostic;
use crate::general::funcs_for_control_comments::ControlComments;

pub fn check_control_comments<'a>(
    path: &'a Path,
    source: &str,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let file = syn::parse_file(source)?;
    let mut scan = Scan(ControlComments::new(source, line_comments(source)));
    scan.visit_file(&file);
    Ok(scan.0.diagnostics(path))
}

struct Scan<'a>(ControlComments<'a>);

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.0.inspect(node.span().start().line, "for loop", None);
        visit::visit_expr_for_loop(self, node);
    }

    fn visit_expr_while(&mut self, node: &'ast syn::ExprWhile) {
        self.0.inspect(node.span().start().line, "while loop", None);
        visit::visit_expr_while(self, node);
    }

    fn visit_expr_loop(&mut self, node: &'ast syn::ExprLoop) {
        self.0.inspect(node.span().start().line, "loop", None);
        visit::visit_expr_loop(self, node);
    }

    fn visit_expr_match(&mut self, node: &'ast syn::ExprMatch) {
        self.0
            .inspect(node.span().start().line, "match expression", None);
        visit::visit_expr_match(self, node);
    }

    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        self.0
            .inspect(node.span().start().line, "if condition", None);
        self.visit_alternatives(node);
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        // A refutable binding can leave the current scope before later statements execute.
        if let Some((_, alternative)) = local.init.as_ref().and_then(|init| init.diverge.as_ref())
            && let Expr::Block(block) = alternative.as_ref()
        {
            self.0.inspect(
                local.span().start().line,
                "let-else binding",
                Some(block.block.brace_token.span.open().start().line),
            );
        }
        visit::visit_local(self, local);
    }

    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        self.0.inspect(arm.span().start().line, "match arm", None);
        // A guard can reject an otherwise matching pattern.
        if let Some((token, _)) = &arm.guard {
            self.0.inspect(token.span.start().line, "match guard", None);
        }
        visit::visit_arm(self, arm);
    }
}

impl Scan<'_> {
    fn visit_alternatives(&mut self, node: &syn::ExprIf) {
        // Inspect nested expressions before moving to the next alternative.
        self.visit_expr(&node.cond);
        self.visit_block(&node.then_branch);
        // The final condition can terminate the chain without a fallback.
        let Some((token, alternative)) = &node.else_branch else {
            return;
        };
        let line = token.span.start().line;
        // Count each alternative once, even when rustfmt joins it to the closing brace.
        match alternative.as_ref() {
            // The nested condition owns the branch and its explanation.
            Expr::If(next) => {
                self.0.inspect(
                    next.span().start().line,
                    "else-if condition",
                    Some(next.then_branch.brace_token.span.open().start().line),
                );
                self.visit_alternatives(next);
            }
            // A fallback has no condition node, so use its else token.
            Expr::Block(block) => {
                self.0.inspect(
                    line,
                    "else branch",
                    Some(block.block.brace_token.span.open().start().line),
                );
                self.visit_expr(alternative);
            }
            // Preserve traversal of attributed or grouped expressions.
            other => self.visit_expr(other),
        }
    }
}
