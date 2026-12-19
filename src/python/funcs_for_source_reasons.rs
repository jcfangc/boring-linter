use std::path::Path;

use rustpython_ast::Visitor;
use rustpython_parser::ast::{self, Expr, Ranged, Stmt};
use rustpython_parser::{Mode, Parse, ParseError, Tok, lexer};

use crate::Diagnostic;
use crate::general::funcs_for_source_reasons::{
    LOOP_BRANCH, MATERIALIZATION, SourceReview, TUPLE, apply_reasons, finding,
};

pub fn review_source<'a>(
    path: &'a Path,
    source: &str,
    mode: SourceReview,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let source = source.replace("\r\n", "\n").replace('\r', "\n");
    let suite = ast::Suite::parse(&source, "<python source>")?;
    let starts: Vec<_> = std::iter::once(0)
        .chain(source.match_indices('\n').map(|(offset, _)| offset + 1))
        .collect();
    let mut scan = Scan {
        path,
        mode,
        starts: &starts,
        source: &source,
        in_loop: false,
        findings: Vec::new(),
    };
    scan.body(suite, false);
    let comments = lexer::lex(&source, Mode::Module).filter_map(|token| {
        let (Tok::Comment(_), span) = token.ok()? else {
            return None;
        };
        let start = span.start().to_usize();
        Some((
            starts.partition_point(|&line| line <= start),
            &source[start..span.end().to_usize()],
        ))
    });
    apply_reasons(&source, comments, &mut scan.findings);
    scan.findings.sort_by_key(|item| item.line);
    Ok(scan.findings)
}

struct Scan<'a, 's> {
    path: &'a Path,
    starts: &'s [usize],
    source: &'s str,
    mode: SourceReview,
    in_loop: bool,
    findings: Vec<Diagnostic<'a>>,
}

impl Scan<'_, '_> {
    fn report(&mut self, node: &impl Ranged, rule: &'static str) {
        let line = self
            .starts
            .partition_point(|&start| start <= node.start().to_usize());
        self.findings.push(finding(self.path, line, rule));
    }

    fn body(&mut self, body: Vec<Stmt>, in_loop: bool) {
        let outer = std::mem::replace(&mut self.in_loop, in_loop);
        for stmt in body {
            self.visit_stmt(stmt);
        }
        self.in_loop = outer;
    }

    fn for_body(&mut self, target: Expr, iter: Expr, body: Vec<Stmt>, otherwise: Vec<Stmt>) {
        self.visit_expr(target);
        self.visit_expr(iter);
        self.body(body, true);
        self.body(otherwise, self.in_loop);
    }

    fn function_body(
        &mut self,
        args: ast::Arguments,
        decorators: Vec<Expr>,
        returns: Option<Box<Expr>>,
        body: Vec<Stmt>,
    ) {
        self.visit_arguments(args);
        for decorator in decorators {
            self.visit_expr(decorator);
        }
        if let Some(returns) = returns {
            self.visit_expr(*returns);
        }
        self.body(body, false);
    }
}

fn constructor(expr: &Expr) -> Option<&str> {
    let Expr::Call(call) = expr else { return None };
    match call.func.as_ref() {
        Expr::Name(name) => Some(name.id.as_str()),
        Expr::Attribute(attr) => {
            let Expr::Name(module) = attr.value.as_ref() else {
                return None;
            };
            match (module.id.as_str(), attr.attr.as_str()) {
                ("collections", "deque") => Some("deque"),
                ("builtins", name) if name != "deque" => Some(name),
                _ => None,
            }
        }
        _ => None,
    }
}

impl Visitor for Scan<'_, '_> {
    fn visit_expr(&mut self, expr: Expr) {
        match self.mode {
            SourceReview::BorrowParameters => {}
            SourceReview::Tuples => {
                if matches!(expr, Expr::Tuple(_)) || constructor(&expr) == Some("tuple") {
                    self.report(&expr, TUPLE);
                }
            }
            SourceReview::Loops => {
                if self.in_loop && matches!(expr, Expr::IfExp(_)) {
                    self.report(&expr, LOOP_BRANCH);
                }
                let materializes = match &expr {
                    Expr::ListComp(_) | Expr::SetComp(_) | Expr::DictComp(_) => true,
                    Expr::List(node) => node.ctx == ast::ExprContext::Load,
                    Expr::Dict(_) | Expr::Set(_) => true,
                    Expr::Tuple(node) => node.ctx == ast::ExprContext::Load,
                    Expr::Call(_) => matches!(
                        constructor(&expr),
                        Some("list" | "tuple" | "set" | "dict" | "sorted" | "deque")
                    ),
                    _ => false,
                };
                if materializes {
                    self.report(&expr, MATERIALIZATION);
                }
            }
        }
        self.generic_visit_expr(expr);
    }

    fn visit_stmt(&mut self, stmt: Stmt) {
        if self.mode == SourceReview::Loops
            && self.in_loop
            && matches!(stmt, Stmt::If(_) | Stmt::Match(_))
        {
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
        let tuple_type = matches!(node.value.as_ref(), Expr::Name(name) if matches!(name.id.as_str(), "tuple" | "Tuple"))
            || matches!(node.value.as_ref(), Expr::Attribute(attr) if attr.attr.as_str() == "Tuple");
        if tuple_type && self.mode == SourceReview::Tuples {
            self.report(&node, TUPLE);
        }
        self.visit_expr(*node.value);
        match *node.slice {
            Expr::Tuple(tuple) => self.generic_visit_expr_tuple(tuple),
            slice => self.visit_expr(slice),
        }
    }

    fn visit_arguments(&mut self, node: ast::Arguments) {
        for arg in node
            .posonlyargs
            .into_iter()
            .chain(node.args)
            .chain(node.kwonlyargs)
        {
            if let Some(annotation) = arg.def.annotation {
                self.visit_expr(*annotation);
            }
            if let Some(default) = arg.default {
                self.visit_expr(*default);
            }
        }
        for arg in node.vararg.into_iter().chain(node.kwarg) {
            if let Some(annotation) = arg.annotation {
                self.visit_expr(*annotation);
            }
        }
    }

    fn visit_keyword(&mut self, node: ast::Keyword) {
        self.visit_expr(node.value);
    }

    fn visit_withitem(&mut self, node: ast::WithItem) {
        self.visit_expr(node.context_expr);
        if let Some(target) = node.optional_vars {
            self.visit_expr(*target);
        }
    }

    fn visit_match_case(&mut self, node: ast::MatchCase) {
        self.visit_pattern(node.pattern);
        if let Some(guard) = node.guard {
            self.visit_expr(*guard);
        }
        for stmt in node.body {
            self.visit_stmt(stmt);
        }
    }

    fn visit_pattern_match_sequence(&mut self, node: ast::PatternMatchSequence) {
        // Both spellings share a Python node; a leading bracket is a list pattern.
        if self.mode == SourceReview::Tuples
            && !self.source[node.start().to_usize()..].starts_with('[')
        {
            self.report(&node, TUPLE);
        }
        self.generic_visit_pattern_match_sequence(node);
    }

    fn visit_comprehension(&mut self, node: ast::Comprehension) {
        self.visit_expr(node.iter);
        self.visit_expr(node.target);
        for expr in node.ifs {
            self.visit_expr(expr);
        }
    }
}
