use std::borrow::Cow;
use std::collections::BTreeSet;
use std::path::Path;

use rustpython_parser::ast::{Constant, ExceptHandler, Expr, Pattern, Ranged, Stmt, Suite};
use rustpython_parser::{Parse, ParseError};

use crate::{Diagnostic, Severity};

pub fn review_string_matches<'a>(
    path: &'a Path,
    source: &str,
    minimum: usize,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let source = if source.contains('\r') {
        Cow::Owned(source.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(source)
    };
    let suite = Suite::parse(&source, "<python source>")?;
    let mut scan = Scan {
        path,
        minimum,
        line_starts: std::iter::once(0)
            .chain(source.match_indices('\n').map(|(offset, _)| offset + 1))
            .collect(),
        findings: Vec::new(),
    };
    scan.suite(&suite);
    Ok(scan.findings)
}

struct Scan<'a> {
    path: &'a Path,
    minimum: usize,
    line_starts: Vec<usize>,
    findings: Vec<Diagnostic<'a>>,
}

impl Scan<'_> {
    fn suite(&mut self, suite: &[Stmt]) {
        for statement in suite {
            match statement {
                Stmt::Match(node) => {
                    let mut values = BTreeSet::new();
                    for case in &node.cases {
                        if case.guard.is_none() {
                            collect_literals(&case.pattern, &mut values);
                        }
                    }
                    if values.len() >= self.minimum {
                        let offset = node.range().start().to_usize();
                        self.findings.push(Diagnostic {
                            rule: "PYTHON_STRING_MATCH",
                            path: self.path,
                            line: self.line_starts.partition_point(|&start| start <= offset),
                            severity: Severity::Review,
                            cause: format!("This match dispatches on {} distinct string literals.", values.len()),
                            remedy: "Use an enum or typed constants if the strings represent a finite internal vocabulary.",
                            exemption_reason: None,
                        });
                    }
                    for case in &node.cases {
                        self.suite(&case.body);
                    }
                }
                Stmt::If(node) => self.branches(&node.body, &node.orelse),
                Stmt::For(node) => self.branches(&node.body, &node.orelse),
                Stmt::AsyncFor(node) => self.branches(&node.body, &node.orelse),
                Stmt::While(node) => self.branches(&node.body, &node.orelse),
                Stmt::FunctionDef(node) => self.suite(&node.body),
                Stmt::AsyncFunctionDef(node) => self.suite(&node.body),
                Stmt::ClassDef(node) => self.suite(&node.body),
                Stmt::With(node) => self.suite(&node.body),
                Stmt::AsyncWith(node) => self.suite(&node.body),
                Stmt::Try(node) => {
                    self.try_body(&node.body, &node.handlers, &node.orelse, &node.finalbody);
                }
                Stmt::TryStar(node) => {
                    self.try_body(&node.body, &node.handlers, &node.orelse, &node.finalbody);
                }
                _ => {}
            }
        }
    }

    fn branches(&mut self, body: &[Stmt], otherwise: &[Stmt]) {
        self.suite(body);
        self.suite(otherwise);
    }

    fn try_body(
        &mut self,
        body: &[Stmt],
        handlers: &[ExceptHandler],
        otherwise: &[Stmt],
        final_body: &[Stmt],
    ) {
        self.suite(body);
        for ExceptHandler::ExceptHandler(handler) in handlers {
            self.suite(&handler.body);
        }
        self.branches(otherwise, final_body);
    }
}

fn collect_literals<'a>(pattern: &'a Pattern, values: &mut BTreeSet<&'a str>) {
    match pattern {
        Pattern::MatchValue(node) => {
            if let Expr::Constant(value) = node.value.as_ref()
                && let Constant::Str(text) = &value.value
            {
                values.insert(text);
            }
        }
        Pattern::MatchOr(node) => {
            for alternative in &node.patterns {
                collect_literals(alternative, values);
            }
        }
        Pattern::MatchAs(node) => {
            if let Some(pattern) = node.pattern.as_deref() {
                collect_literals(pattern, values);
            }
        }
        _ => {}
    }
}
