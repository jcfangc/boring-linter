use std::borrow::Cow;
use std::path::Path;

use rustpython_parser::ast::{self, Ranged, Stmt};
use rustpython_parser::{Parse, ParseError};

use crate::Diagnostic;
use crate::general::funcs_for_nesting::nesting_diagnostic;

pub fn check_nesting<'a>(
    path: &'a Path,
    source: &str,
    limit: usize,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let source = if source.contains('\r') {
        Cow::Owned(source.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(source)
    };
    let suite = ast::Suite::parse(&source, "<python source>")?;
    let mut scan = Scan {
        source: &source,
        line_starts: std::iter::once(0)
            .chain(source.match_indices('\n').map(|(offset, _)| offset + 1))
            .collect(),
        limit,
        lines: Vec::new(),
    };
    scan.suite(&suite, 0);
    scan.lines.sort_unstable();
    scan.lines.dedup();
    Ok(scan
        .lines
        .into_iter()
        .map(|line| nesting_diagnostic(path, line, limit))
        .collect())
}

struct Scan<'a> {
    source: &'a str,
    line_starts: Vec<usize>,
    limit: usize,
    lines: Vec<usize>,
}

impl Scan<'_> {
    fn suite(&mut self, suite: &[Stmt], depth: usize) {
        for statement in suite {
            self.statement(statement, depth);
        }
    }

    fn statement(&mut self, statement: &Stmt, depth: usize) {
        let start = statement.range().start().to_usize();
        match statement {
            Stmt::If(node) => {
                self.branch(start, depth, &node.body);
                if let [other @ Stmt::If(next)] = node.orelse.as_slice()
                    && self
                        .source
                        .get(next.range.start().to_usize()..)
                        .is_some_and(|source| source.starts_with("elif"))
                {
                    self.statement(other, depth);
                } else {
                    self.suite(&node.orelse, depth + 1);
                }
            }
            Stmt::For(node) => {
                self.branch(start, depth, &node.body);
                self.suite(&node.orelse, depth + 1);
            }
            Stmt::AsyncFor(node) => {
                self.branch(start, depth, &node.body);
                self.suite(&node.orelse, depth + 1);
            }
            Stmt::While(node) => {
                self.branch(start, depth, &node.body);
                self.suite(&node.orelse, depth + 1);
            }
            Stmt::Match(node) => {
                self.report(start, depth);
                for case in &node.cases {
                    self.suite(&case.body, depth + 1);
                }
            }
            Stmt::FunctionDef(node) => self.suite(&node.body, 0),
            Stmt::AsyncFunctionDef(node) => self.suite(&node.body, 0),
            Stmt::ClassDef(node) => self.suite(&node.body, 0),
            Stmt::With(node) => self.suite(&node.body, depth),
            Stmt::AsyncWith(node) => self.suite(&node.body, depth),
            Stmt::Try(node) => self.try_suites(
                &node.body,
                &node.handlers,
                &node.orelse,
                &node.finalbody,
                depth,
            ),
            Stmt::TryStar(node) => self.try_suites(
                &node.body,
                &node.handlers,
                &node.orelse,
                &node.finalbody,
                depth,
            ),
            _ => {}
        }
    }

    fn branch(&mut self, start: usize, depth: usize, body: &[Stmt]) {
        self.report(start, depth);
        self.suite(body, depth + 1);
    }

    fn report(&mut self, start: usize, depth: usize) {
        if depth == self.limit {
            self.lines
                .push(self.line_starts.partition_point(|&offset| offset <= start));
        }
    }

    fn try_suites(
        &mut self,
        body: &[Stmt],
        handlers: &[ast::ExceptHandler],
        otherwise: &[Stmt],
        finalbody: &[Stmt],
        depth: usize,
    ) {
        self.suite(body, depth);
        for ast::ExceptHandler::ExceptHandler(handler) in handlers {
            self.suite(&handler.body, depth);
        }
        self.suite(otherwise, depth);
        self.suite(finalbody, depth);
    }
}
