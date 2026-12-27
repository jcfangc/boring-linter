//! theme: control_comments
//! Locate Rust control flow in parsed expressions and match arms.

use std::path::Path;
use syn::Expr;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

use super::line_comments;
use crate::Diagnostic;
use crate::general::funcs_for_control_comments::ControlComments;

const BOM: char = '\u{feff}';
const FOR: &str = "for loop";
const WHILE: &str = "while loop";
const LOOP: &str = "loop";
const MATCH: &str = "match expression";
const IF: &str = "if condition";
const LET_ELSE: &str = "let-else binding";
const ARM: &str = "match arm";
const GUARD: &str = "match guard";
const ELSE_IF: &str = "else-if condition";
const ELSE: &str = "else branch";

pub fn check_control_comments<'a>(
    path: &'a Path,
    source: &str,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let source = source.strip_prefix(BOM).unwrap_or(source);
    let file = syn::parse_file(source)?;
    let mut scan = Scan(ControlComments::new(source, line_comments(source)));
    scan.visit_file(&file);
    Ok(scan.0.diagnostics(path))
    // boring:reason[51] Consume explanation credits across the entire file before producing diagnostics.
}

// boring:reason[69] Adapt the shared comment tracker to Rust traversal without adding Rust dependencies to its Python caller.
struct Scan<'a>(ControlComments<'a>);

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_expr_for_loop(&mut self, node: &'ast syn::ExprForLoop) {
        self.0.inspect(node.span().start().line, FOR, None);
        visit::visit_expr_for_loop(self, node);
    }

    fn visit_expr_while(&mut self, node: &'ast syn::ExprWhile) {
        self.0.inspect(node.span().start().line, WHILE, None);
        visit::visit_expr_while(self, node);
    }

    fn visit_expr_loop(&mut self, node: &'ast syn::ExprLoop) {
        self.0.inspect(node.span().start().line, LOOP, None);
        visit::visit_expr_loop(self, node);
    }

    fn visit_expr_match(&mut self, node: &'ast syn::ExprMatch) {
        self.0.inspect(node.span().start().line, MATCH, None);
        visit::visit_expr_match(self, node);
    }

    fn visit_expr_if(&mut self, node: &'ast syn::ExprIf) {
        self.0.inspect(node.span().start().line, IF, None);
        self.visit_alternatives(node);
    }

    fn visit_local(&mut self, local: &'ast syn::Local) {
        // A refutable binding can leave the current scope before later statements execute.
        if let Some(branch) = local.init.as_ref().and_then(|init| init.diverge.as_ref())
            && let Expr::Block(block) = branch.1.as_ref()
        {
            // Also accept the first explanation inside the diverging block.
            let body = &block.block;
            let braces = &body.brace_token;
            let delimiters = braces.span;
            self.0.inspect(
                local.span().start().line,
                LET_ELSE,
                Some(delimiters.open().start().line),
            );
        }
        visit::visit_local(self, local);
    }

    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        self.0.inspect(arm.span().start().line, ARM, None);
        // A guard can reject an otherwise matching pattern.
        if let Some(guard) = &arm.guard {
            // The guard keyword can begin on a new line.
            let token = &guard.0;
            self.0.inspect(token.span.start().line, GUARD, None);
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
        let Some(branch) = &node.else_branch else {
            // The last condition has already been traversed.
            return;
        };
        let token = &branch.0;
        let alternative = &branch.1;
        let line = token.span.start().line;
        // Count each alternative once, even when rustfmt joins it to the closing brace.
        match alternative.as_ref() {
            // The nested condition owns the branch and its explanation.
            Expr::If(next) => {
                // Use the body opener for an explanation after a multiline condition.
                let body = &next.then_branch;
                let braces = &body.brace_token;
                let delimiters = braces.span;
                self.0.inspect(
                    next.span().start().line,
                    ELSE_IF,
                    Some(delimiters.open().start().line),
                );
                self.visit_alternatives(next);
            }
            // A fallback has no condition node, so use its else token.
            Expr::Block(block) => {
                // Retain the else line even when its opening brace is on another line.
                let body = &block.block;
                let braces = &body.brace_token;
                let delimiters = braces.span;
                self.0
                    .inspect(line, ELSE, Some(delimiters.open().start().line));
                self.visit_expr(alternative);
            }
            // Preserve traversal of attributed or grouped expressions.
            other => self.visit_expr(other),
        }
    }
}
#[cfg(test)]
mod test_support_for_check_control_comments;
#[cfg(test)]
mod tests_for_check_control_comments;
#[cfg(test)]
mod tests_for_visit_alternatives;
#[cfg(test)]
mod tests_for_visit_arm;
#[cfg(test)]
mod tests_for_visit_expr_for_loop;
#[cfg(test)]
mod tests_for_visit_expr_if;
#[cfg(test)]
mod tests_for_visit_expr_loop;
#[cfg(test)]
mod tests_for_visit_expr_match;
#[cfg(test)]
mod tests_for_visit_expr_while;
#[cfg(test)]
mod tests_for_visit_local;
