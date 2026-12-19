use std::collections::BTreeSet;
use std::path::Path;

use rustpython_ast::Visitor;
use rustpython_parser::ast::{self, Expr, Ranged, Stmt};
use rustpython_parser::{Parse, ParseError};

use crate::{Diagnostic, Severity};

pub fn review_variable_annotations<'a>(
    path: &'a Path,
    source: &str,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let source = source.replace("\r\n", "\n").replace('\r', "\n");
    let suite = ast::Suite::parse(&source, "<engineering script>")?;
    let mut scan = Scan {
        path,
        line_starts: std::iter::once(0)
            .chain(source.match_indices('\n').map(|(offset, _)| offset + 1))
            .collect(),
        bindings: BTreeSet::new(),
        findings: Vec::new(),
    };
    for statement in suite {
        scan.visit_stmt(statement);
    }
    Ok(scan.findings)
}

struct Scan<'a> {
    path: &'a Path,
    line_starts: Vec<usize>,
    bindings: BTreeSet<String>,
    findings: Vec<Diagnostic<'a>>,
}

impl Scan<'_> {
    fn scope(&mut self, bindings: BTreeSet<String>, body: Vec<Stmt>) {
        let outer = std::mem::replace(&mut self.bindings, bindings);
        for statement in body {
            self.visit_stmt(statement);
        }
        self.bindings = outer;
    }
}

impl Visitor for Scan<'_> {
    // RustPython's default match-case visitor skips the body. A case does not
    // introduce a new scope, so its assignments share the enclosing bindings.
    fn visit_match_case(&mut self, node: ast::MatchCase) {
        for statement in node.body {
            self.visit_stmt(statement);
        }
    }

    fn visit_stmt_assign(&mut self, node: ast::StmtAssign) {
        if let [Expr::Name(name)] = node.targets.as_slice()
            && self.bindings.insert(name.id.to_string())
        {
            let offset = u32::from(name.start()) as usize;
            self.findings.push(Diagnostic {
                rule: "PYTHON_SCRIPT_VARIABLE_ANNOTATION",
                path: self.path,
                line: self.line_starts.partition_point(|start| *start <= offset),
                severity: Severity::Review,
                cause: format!(
                    "The first simple assignment to {} has no explicit type annotation.",
                    name.id
                ),
                remedy: "Add a type annotation at the variable declaration.",
                exemption_reason: None,
            });
        }
    }

    fn visit_stmt_ann_assign(&mut self, node: ast::StmtAnnAssign) {
        if let Expr::Name(name) = *node.target {
            self.bindings.insert(name.id.to_string());
        }
    }

    fn visit_stmt_function_def(&mut self, node: ast::StmtFunctionDef) {
        self.scope(parameters(&node.args), node.body);
    }

    fn visit_stmt_async_function_def(&mut self, node: ast::StmtAsyncFunctionDef) {
        self.scope(parameters(&node.args), node.body);
    }

    fn visit_stmt_class_def(&mut self, node: ast::StmtClassDef) {
        self.scope(BTreeSet::new(), node.body);
    }

    fn visit_stmt_global(&mut self, node: ast::StmtGlobal) {
        self.bindings
            .extend(node.names.into_iter().map(|name| name.to_string()));
    }

    fn visit_stmt_nonlocal(&mut self, node: ast::StmtNonlocal) {
        self.bindings
            .extend(node.names.into_iter().map(|name| name.to_string()));
    }
}

fn parameters(args: &ast::Arguments) -> BTreeSet<String> {
    args.posonlyargs
        .iter()
        .chain(&args.args)
        .chain(&args.kwonlyargs)
        .map(|arg| arg.def.arg.to_string())
        .chain(
            args.vararg
                .iter()
                .chain(&args.kwarg)
                .map(|arg| arg.arg.to_string()),
        )
        .collect()
}
