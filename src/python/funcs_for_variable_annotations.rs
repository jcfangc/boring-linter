//! theme: variable_annotations
//! Keep track of which Python names already have annotations before reporting bare assignments.

use super::source_lines::{SourceLines, normalize};
use std::collections::BTreeSet;
use std::path::Path;

use rustpython_ast::Visitor;
use rustpython_parser::ast::{self, Expr, Ranged, Stmt};
use rustpython_parser::{Parse, ParseError};

use crate::{Diagnostic, Severity};

const SCRIPT: &str = "<engineering script>";
const RULE: &str = "PYTHON_SCRIPT_VARIABLE_ANNOTATION";
const REMEDY: &str = "Add a type annotation at the variable declaration.";

pub fn review_variable_annotations<'a>(
    path: &'a Path,
    source: &str,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = normalize(source);
    let suite = ast::Suite::parse(&source, SCRIPT)?;
    let mut scan = Scan {
        path,
        line_starts: SourceLines::new(&source),
        // boring:reason[24] Keep one key per distinct name for subsequent assignments in this scope.
        bindings: BTreeSet::new(),
        // boring:reason[24] Return at most one report per distinct simple name per scope.
        findings: Vec::new(),
    };
    // A declaration affects only subsequent statements.
    for statement in suite {
        // Preserve module source order.
        scan.visit_stmt(statement);
    }
    Ok(scan.findings)
    // boring:reason[51] Earlier declarations must remain visible until the last statement has been checked.
}

// Keep the current namespace separate from file-wide diagnostic coordinates.
struct Scan<'a> {
    path: &'a Path,
    line_starts: SourceLines,
    bindings: BTreeSet<String>,
    findings: Vec<Diagnostic<'a>>,
}

impl Scan<'_> {
    fn scope(
        &mut self,
        // boring:reason[50] Move the new name set into the visitor for in-place updates.
        bindings: BTreeSet<String>,
        // boring:reason[50] RustPython consumes each owned statement during traversal.
        body: Vec<Stmt>,
    ) {
        let outer = std::mem::replace(&mut self.bindings, bindings);
        // Only declarations inside this body may extend its initial bindings.
        for statement in body {
            // Visit before restoring the enclosing namespace.
            self.visit_stmt(statement);
        }
        self.bindings = outer;
    }
}

impl Visitor for Scan<'_> {
    // RustPython's default match-case visitor skips the body. A case does not
    // introduce a new scope, so its assignments share the enclosing bindings.
    fn visit_match_case(&mut self, node: ast::MatchCase) {
        // A case body executes in statement order.
        for statement in node.body {
            // Preserve bindings for subsequent cases.
            self.visit_stmt(statement);
        }
    }

    fn visit_stmt_assign(&mut self, node: ast::StmtAssign) {
        // Report the first simple assignment and remember that the name was reviewed.
        if let [Expr::Name(name)] = node.targets.as_slice()
            && self.bindings.insert(name.id.to_string())
        {
            // Highlight the target rather than a multiline value.
            let offset = u32::from(name.start()) as usize;
            self.findings.push(Diagnostic {
                rule: RULE,
                path: self.path,
                line: self.line_starts.line(offset),
                severity: Severity::Review,
                cause: format!(
                    "The first simple assignment to {} has no explicit type annotation.",
                    name.id
                ),
                remedy: REMEDY,
                exemption_reason: None,
            });
        }
    }

    fn visit_stmt_ann_assign(&mut self, node: ast::StmtAnnAssign) {
        // An attribute annotation does not declare a local variable.
        if let Expr::Name(name) = *node.target {
            // Forward declarations count even without an initializer.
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
        // boring:reason[24] A fresh set isolates the names declared by this class from its enclosing namespace.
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
    // boring:reason[24] Seed the new scope once with every parameter, bounded by the signature length.
    args.posonlyargs
        .iter()
        .chain(&args.args)
        .chain(&args.kwonlyargs)
        .map(|arg| &arg.def)
        .map(|definition| definition.arg.to_string())
        .chain(
            args.vararg
                .iter()
                .chain(&args.kwarg)
                .map(|arg| arg.arg.to_string()),
        )
        .collect()
}
#[cfg(test)]
mod test_support_for_review_variable_annotations;
#[cfg(test)]
mod tests_for_parameters;
#[cfg(test)]
mod tests_for_review_variable_annotations;
#[cfg(test)]
mod tests_for_scope;
#[cfg(test)]
mod tests_for_visit_match_case;
#[cfg(test)]
mod tests_for_visit_stmt_ann_assign;
#[cfg(test)]
mod tests_for_visit_stmt_assign;
#[cfg(test)]
mod tests_for_visit_stmt_async_function_def;
#[cfg(test)]
mod tests_for_visit_stmt_class_def;
#[cfg(test)]
mod tests_for_visit_stmt_function_def;
#[cfg(test)]
mod tests_for_visit_stmt_global;
#[cfg(test)]
mod tests_for_visit_stmt_nonlocal;
