//! theme: source_reasons
//! Relate Python materialization, loop and tuple sites to their lexer-confirmed comments.

use super::source_lines::{SourceLines, normalize};
use std::path::Path;

use rustpython_ast::Visitor;
use rustpython_parser::ast::{self, Expr, Ranged, Stmt};
use rustpython_parser::{Mode, Parse, ParseError, Tok, lexer};

use crate::Diagnostic;
use crate::general::funcs_for_source_reasons::{
    LOOP_BRANCH, MATERIALIZATION, SourceReview, TUPLE, apply_reasons, finding,
};

const SOURCE_NAME: &str = "<python source>";
const BUILTINS: &str = "builtins";
const COLLECTIONS: &str = "collections";
const DEQUE: &str = "deque";
const TUPLE_NAME: &str = "tuple";
const TYPING_TUPLE: &str = "Tuple";
const EAGER: &[&str] = &["list", TUPLE_NAME, "set", "dict", "sorted", DEQUE];
const LIST_START: char = '[';

pub fn review_source<'a>(
    path: &'a Path,
    source: &str,
    // boring:reason[50] Copy the selected review family into the AST visitor.
    mode: SourceReview,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = normalize(source);
    let suite = ast::Suite::parse(&source, SOURCE_NAME)?;
    let starts = SourceLines::new(&source);
    let mut scan = Scan {
        path,
        mode,
        starts: &starts,
        source: &source,
        in_loop: false,
        // boring:reason[24] Buffer candidates for the subsequent reason pass and sort by physical source line.
        findings: Vec::new(),
    };
    scan.body(suite, false);
    let comments = lexer::lex(&source, Mode::Module).filter_map(|token| {
        // Only comments confirmed by the lexer may suppress a finding.
        // boring:reason[26] RustPython returns the token and byte span together for line lookup.
        let (Tok::Comment(_), span) = token.ok()? else {
            // Strings can contain identical text without authorizing an approval.
            return None;
        };
        let start = span.start().to_usize();
        Some(starts.line(start))
    });
    apply_reasons(&source, comments, &mut scan.findings);
    scan.findings.sort_by_key(|item| item.line);
    Ok(scan.findings)
    // boring:reason[51] Traversal, local approvals and final ordering all modify the same report before return.
}

// Retain normalized source bytes for pattern syntax not distinguished in the AST.
struct Scan<'a, 's> {
    path: &'a Path,
    starts: &'s SourceLines,
    source: &'s str,
    mode: SourceReview,
    in_loop: bool,
    findings: Vec<Diagnostic<'a>>,
}

impl Scan<'_, '_> {
    fn report(&mut self, node: &impl Ranged, rule: &'static str) {
        let line = self.starts.line(node.start().to_usize());
        self.findings.push(finding(self.path, line, rule));
    }

    // boring:reason[50] RustPython transfers ownership of each statement to its visitor.
    fn body(&mut self, body: Vec<Stmt>, in_loop: bool) {
        let outer = std::mem::replace(&mut self.in_loop, in_loop);
        // Process statements in lexical order while the enclosing loop flag is active.
        for stmt in body {
            // Nested scopes restore the flag before the next sibling.
            self.visit_stmt(stmt);
        }
        self.in_loop = outer;
    }

    // boring:reason[50] Consume the parser-owned target, iterable and both suites without cloning their subtrees.
    fn for_body(&mut self, target: Expr, iter: Expr, body: Vec<Stmt>, otherwise: Vec<Stmt>) {
        self.visit_expr(target);
        self.visit_expr(iter);
        self.body(body, true);
        self.body(otherwise, self.in_loop);
    }

    fn function_body(
        &mut self,
        // boring:reason[50] Consume each argument node through the RustPython visitor.
        args: ast::Arguments,
        // boring:reason[50] Transfer each decorator expression directly to visit_expr.
        decorators: Vec<Expr>,
        // boring:reason[50] Move the optional return annotation out of its AST box.
        returns: Option<Box<Expr>>,
        // boring:reason[50] The nested body consumes its statement list after signature traversal.
        body: Vec<Stmt>,
    ) {
        self.visit_arguments(args);
        // Decorators are evaluated in the outer scope.
        for decorator in decorators {
            // Their arguments can contain independent allocations.
            self.visit_expr(decorator);
        }
        // The return annotation may itself declare an anonymous tuple.
        if let Some(returns) = returns {
            // Visit the annotation before resetting loop context for the function.
            self.visit_expr(*returns);
        }
        self.body(body, false);
    }
}

fn constructor(expr: &Expr) -> Option<&str> {
    // Only an invocation materializes a constructor result.
    let Expr::Call(call) = expr else {
        // Referring to the callable does not invoke it.
        return None;
    };
    // Resolve the bare or directly qualified syntactic spelling.
    match call.func.as_ref() {
        // A bare builtin spelling is a review candidate.
        Expr::Name(name) => Some(name.id.as_str()),
        // Qualified constructors require a recognized module.
        Expr::Attribute(attr) => {
            // Chains with extra owners do not establish a builtin call.
            let Expr::Name(module) = attr.value.as_ref() else {
                // Do not guess the result of another expression.
                return None;
            };
            let name = attr.attr.as_str();
            // Keep deque in collections, not the builtin namespace.
            match module.id.as_str() {
                // Only deque is a supported collections constructor.
                COLLECTIONS => (name == DEQUE).then_some(name),
                // Builtin names are further filtered by the selected rule.
                BUILTINS => (name != DEQUE).then_some(name),
                // External modules may expose unrelated callables of the same name.
                _ => None,
            }
        }
        // Calls through arbitrary expressions require semantic resolution.
        _ => None,
    }
}

impl Visitor for Scan<'_, '_> {
    fn visit_expr(&mut self, expr: Expr) {
        // Dispatch each expression to the requested check family.
        match self.mode {
            // The borrowing policy applies only to Rust signatures.
            SourceReview::BorrowParameters => {}
            // A tuple can be constructed with either syntax.
            SourceReview::Tuples => {
                // Detect tuple displays and direct constructor calls independently of their contents.
                if matches!(expr, Expr::Tuple(_)) || constructor(&expr) == Some(TUPLE_NAME) {
                    // Report the outer expression before visiting any nested values.
                    self.report(&expr, TUPLE);
                }
            }
            // Materialization checks share a traversal with loop decisions.
            SourceReview::Loops => {
                // A conditional expression also selects a branch during iteration.
                if self.in_loop && matches!(expr, Expr::IfExp(_)) {
                    // Anchor on the conditional rather than its arms.
                    self.report(&expr, LOOP_BRANCH);
                }
                // Identify eager containers without treating assignments as construction.
                let materializes = match &expr {
                    // Comprehensions that return containers must store their members.
                    Expr::ListComp(_) | Expr::SetComp(_) | Expr::DictComp(_) => true,
                    // List destructuring in a store context does not allocate a list.
                    Expr::List(node) => node.ctx == ast::ExprContext::Load,
                    // Dictionary and set displays always create containers.
                    Expr::Dict(_) | Expr::Set(_) => true,
                    // Tuple assignment targets are not allocations.
                    Expr::Tuple(node) => node.ctx == ast::ExprContext::Load,
                    // Restrict calls to recognized materializing builtins.
                    Expr::Call(_) => constructor(&expr).is_some_and(|name| EAGER.contains(&name)),
                    // Generator expressions and other calls are outside this rule.
                    _ => false,
                };
                // Only explicit collection evidence warrants a finding.
                if materializes {
                    // Keep one record per expression even on a shared line.
                    self.report(&expr, MATERIALIZATION);
                }
            }
        }
        self.generic_visit_expr(expr);
    }

    fn visit_stmt(&mut self, stmt: Stmt) {
        // Only decisions executed inside a loop body count for this rule.
        if self.mode == SourceReview::Loops
            && self.in_loop
            && matches!(stmt, Stmt::If(_) | Stmt::Match(_))
        {
            // A match statement contributes one decision regardless of case count.
            self.report(&stmt, LOOP_BRANCH);
        }
        self.generic_visit_stmt(stmt);
    }

    fn visit_stmt_for(&mut self, node: ast::StmtFor) {
        self.for_body(*node.target, *node.iter, node.body, node.orelse);
    }

    fn visit_stmt_async_for(&mut self, node: ast::StmtAsyncFor) {
        self.for_body(*node.target, *node.iter, node.body, node.orelse);
    }

    fn visit_stmt_while(&mut self, node: ast::StmtWhile) {
        self.visit_expr(*node.test);
        self.body(node.body, true);
        self.body(node.orelse, self.in_loop);
    }

    fn visit_stmt_function_def(&mut self, node: ast::StmtFunctionDef) {
        self.function_body(*node.args, node.decorator_list, node.returns, node.body);
    }

    fn visit_stmt_async_function_def(&mut self, node: ast::StmtAsyncFunctionDef) {
        self.function_body(*node.args, node.decorator_list, node.returns, node.body);
    }

    fn visit_expr_lambda(&mut self, node: ast::ExprLambda) {
        self.visit_arguments(*node.args);
        let outer = std::mem::replace(&mut self.in_loop, false);
        self.visit_expr(*node.body);
        self.in_loop = outer;
    }

    fn visit_expr_subscript(&mut self, node: ast::ExprSubscript) {
        // A builtin tuple type can be spelled with its explicit module path.
        let tuple_type = match node.value.as_ref() {
            // Builtin and imported typing constructors.
            Expr::Name(name) => matches!(name.id.as_str(), TUPLE_NAME | TYPING_TUPLE),
            // Retain qualified typing aliases and require builtins for lowercase tuple.
            Expr::Attribute(attr) => {
                // A user-defined module's lowercase tuple is not a builtin spelling.
                let name = attr.attr.as_str();
                name == TYPING_TUPLE
                    || name == TUPLE_NAME
                        && matches!(attr.value.as_ref(),Expr::Name(module) if module.id.as_str()==BUILTINS)
            }
            // Arbitrary indexed expressions provide no tuple-type evidence.
            _ => false,
        };
        // Generic arguments alone do not prove that the enclosing type is a tuple.
        if tuple_type && self.mode == SourceReview::Tuples {
            // Anchor the type obligation on its constructor.
            self.report(&node, TUPLE);
        }
        self.visit_expr(*node.value);
        // A subscript with multiple dimensions is represented as a synthetic tuple.
        match *node.slice {
            // Inspect its members without treating indexing as tuple construction.
            Expr::Tuple(tuple) => self.generic_visit_expr_tuple(tuple),
            // A single subscript can still contain an eager constructor.
            slice => self.visit_expr(slice),
        }
    }

    fn visit_arguments(&mut self, node: ast::Arguments) {
        // Ordinary and keyword-only parameters may carry annotations and defaults.
        for arg in node
            .posonlyargs
            .into_iter()
            .chain(node.args)
            .chain(node.kwonlyargs)
        {
            // RustPython stores the declaration separately from the default expression.
            let definition = arg.def;
            // boring:reason[25] Each parameter can independently declare a tuple annotation.
            if let Some(annotation) = definition.annotation {
                // Consume the annotation before the parameter's default.
                self.visit_expr(*annotation);
            }
            // boring:reason[25] Default expressions execute in the enclosing scope.
            if let Some(default) = arg.default {
                // A default container is materialized once per function definition.
                self.visit_expr(*default);
            }
        }
        // Variadic parameters carry annotations but never defaults.
        for arg in node.vararg.into_iter().chain(node.kwarg) {
            // boring:reason[25] Either variadic form can omit its annotation.
            if let Some(annotation) = arg.annotation {
                // Visit only the provided type expression.
                self.visit_expr(*annotation);
            }
        }
    }

    fn visit_keyword(&mut self, node: ast::Keyword) {
        self.visit_expr(node.value);
    }

    fn visit_withitem(&mut self, node: ast::WithItem) {
        self.visit_expr(node.context_expr);
        // A context manager may destructure its return value.
        if let Some(target) = node.optional_vars {
            // Preserve tuple binding evidence after visiting the context expression.
            self.visit_expr(*target);
        }
    }

    fn visit_match_case(&mut self, node: ast::MatchCase) {
        self.visit_pattern(node.pattern);
        // Case guards may contain their own conditional expressions.
        if let Some(guard) = node.guard {
            // Inspect guard expressions before the case body.
            self.visit_expr(*guard);
        }
        // The enclosing loop context also applies to the selected case.
        for stmt in node.body {
            // Nested decisions remain independent from the match itself.
            self.visit_stmt(stmt);
        }
    }

    fn visit_pattern_match_sequence(&mut self, node: ast::PatternMatchSequence) {
        // Both spellings share a Python node; a leading bracket is a list pattern.
        if self.mode == SourceReview::Tuples
            && !self.source[node.start().to_usize()..].starts_with(LIST_START)
        {
            // Bind the finding to the pattern rather than the case keyword.
            self.report(&node, TUPLE);
        }
        self.generic_visit_pattern_match_sequence(node);
    }

    fn visit_comprehension(&mut self, node: ast::Comprehension) {
        self.visit_expr(node.iter);
        self.visit_expr(node.target);
        // Comprehension filters can contain constructors and nested expressions.
        for expr in node.ifs {
            // Keep each filter visible even when the result expression is lazy.
            self.visit_expr(expr);
        }
    }
}

#[cfg(test)]
mod test_support_for_review_source;

#[cfg(test)]
mod tests_for_body;

#[cfg(test)]
mod tests_for_constructor;

#[cfg(test)]
mod tests_for_for_body;

#[cfg(test)]
mod tests_for_function_body;

#[cfg(test)]
mod tests_for_report;

#[cfg(test)]
mod tests_for_review_source;

#[cfg(test)]
mod tests_for_visit_arguments;

#[cfg(test)]
mod tests_for_visit_comprehension;

#[cfg(test)]
mod tests_for_visit_expr;

#[cfg(test)]
mod tests_for_visit_expr_lambda;

#[cfg(test)]
mod tests_for_visit_expr_subscript;

#[cfg(test)]
mod tests_for_visit_keyword;

#[cfg(test)]
mod tests_for_visit_match_case;

#[cfg(test)]
mod tests_for_visit_pattern_match_sequence;

#[cfg(test)]
mod tests_for_visit_stmt;

#[cfg(test)]
mod tests_for_visit_stmt_async_for;

#[cfg(test)]
mod tests_for_visit_stmt_async_function_def;

#[cfg(test)]
mod tests_for_visit_stmt_for;

#[cfg(test)]
mod tests_for_visit_stmt_function_def;

#[cfg(test)]
mod tests_for_visit_stmt_while;

#[cfg(test)]
mod tests_for_visit_withitem;
