use std::path::Path;

use rustpython_parser::ast::{Constant, Expr, Ranged, Stmt, Suite};
use rustpython_parser::{Parse, ParseError};

use crate::{Diagnostic, Severity};

pub fn check_result_tuples<'a>(
    path: &'a Path,
    source: &str,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = source
        .strip_prefix('\u{feff}')
        .unwrap_or(source)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let suite = Suite::parse(&source, "<python source>")?;
    let line_starts: Vec<_> = std::iter::once(0)
        .chain(source.match_indices('\n').map(|(offset, _)| offset + 1))
        .collect();
    let mut scan = Scan {
        path,
        line_starts: &line_starts,
        findings: Vec::new(),
    };
    scan.suite(&suite, "");
    Ok(scan.findings)
}

struct Scan<'a, 'source> {
    path: &'a Path,
    line_starts: &'source [usize],
    findings: Vec<Diagnostic<'a>>,
}

impl Scan<'_, '_> {
    fn suite(&mut self, suite: &[Stmt], prefix: &str) {
        for statement in suite {
            match statement {
                Stmt::FunctionDef(function) => {
                    self.signature(prefix, function.name.as_str(), function.returns.as_deref());
                }
                Stmt::AsyncFunctionDef(function) => {
                    self.signature(prefix, function.name.as_str(), function.returns.as_deref());
                }
                Stmt::ClassDef(class) => {
                    self.suite(&class.body, &format!("{prefix}{}.", class.name));
                }
                _ => {}
            }
        }
    }

    fn signature(&mut self, prefix: &str, name: &str, annotation: Option<&Expr>) {
        let Some(annotation) = annotation else {
            return;
        };
        let Some(arity) = fixed_tuple_arity(annotation) else {
            return;
        };
        let offset = annotation.range().start().to_usize();
        self.findings.push(Diagnostic {
            rule: "PYTHON_RESULT_TUPLE",
            path: self.path,
            line: self.line_starts.partition_point(|start| *start <= offset),
            severity: Severity::Review,
            cause: format!(
                "Function {prefix}{name} declares a return tuple with {arity} positional items."
            ),
            remedy: "Use a named type if the returned items form one business result.",
            exemption_reason: None,
        });
    }
}

fn fixed_tuple_arity(annotation: &Expr) -> Option<usize> {
    let Expr::Subscript(annotation) = annotation else {
        return None;
    };
    let is_tuple = match annotation.value.as_ref() {
        Expr::Name(name) => name.id.as_str() == "tuple",
        Expr::Attribute(attribute) => {
            attribute.attr.as_str() == "Tuple"
                && matches!(attribute.value.as_ref(), Expr::Name(name) if name.id.as_str() == "typing")
        }
        _ => false,
    };
    let Expr::Tuple(items) = annotation.slice.as_ref() else {
        return None;
    };
    (is_tuple && items.elts.len() >= 2 && !items.elts.iter().any(is_variable_slot))
        .then_some(items.elts.len())
}

fn is_variable_slot(item: &Expr) -> bool {
    match item {
        Expr::Constant(value) => value.value == Constant::Ellipsis,
        Expr::Starred(_) => true,
        Expr::Subscript(value) => match value.value.as_ref() {
            Expr::Name(name) => name.id.as_str() == "Unpack",
            Expr::Attribute(attribute) => attribute.attr.as_str() == "Unpack",
            _ => false,
        },
        _ => false,
    }
}
