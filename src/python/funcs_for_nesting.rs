//! theme: nesting
//! Count active Python control suites without carrying the parent depth into a nested function.

use super::source_lines::{SourceLines, normalize};
use std::path::Path;

use rustpython_parser::ast::{self, Ranged, Stmt};
use rustpython_parser::{Parse, ParseError};

use crate::Diagnostic;
use crate::general::funcs_for_nesting::nesting_diagnostics;
const INPUT: &str = "<python source>";
const ELIF: &str = "elif";
const ROOT: usize = 0;
const LEVEL: usize = 1;

pub fn check_nesting<'a>(
    path: &'a Path,
    source: &str,
    limit: usize,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = normalize(source);
    let suite = ast::Suite::parse(&source, INPUT)?;
    let mut scan = Scan {
        source: &source,
        line_starts: SourceLines::new(&source),
        limit,
        // boring:reason[24] Retain only threshold crossings for source-order sorting and line deduplication.
        lines: Vec::new(),
    };
    scan.suite(&suite, ROOT);
    Ok(nesting_diagnostics(path, scan.lines, limit))
    // boring:reason[51] All sibling scopes contribute lines before the final report consumes the visitor.
}

// Keep the threshold and candidate lines local to one parsed input.
struct Scan<'a> {
    source: &'a str,
    line_starts: SourceLines,
    limit: usize,
    lines: Vec<usize>,
}

impl Scan<'_> {
    fn suite(&mut self, suite: &[Stmt], depth: usize) {
        // Siblings enter at the same starting depth.
        for statement in suite {
            // Each statement decides how its children affect depth.
            self.statement(statement, depth);
        }
    }

    fn statement(&mut self, statement: &Stmt, depth: usize) {
        let start = statement.range().start().to_usize();
        // Only branch and loop suites add a level.
        match statement {
            // An elif shares the preceding if level.
            Stmt::If(node) => {
                // Check the opener before descending into its body.
                self.branch(start, depth, &node.body);
                // The AST also represents an if nested in else as a single child.
                if let [other @ Stmt::If(next)] = node.orelse.as_slice()
                    && self
                        .source
                        .get(next.range.start().to_usize()..)
                        .is_some_and(|source| source.starts_with(ELIF))
                {
                    // Only a literal elif stays at the original level.
                    self.statement(other, depth);
                } else {
                    // Explicit else retains the decision as an ancestor.
                    self.suite(&node.orelse, depth + LEVEL);
                }
            }
            // Loop completion and iteration bodies are siblings.
            Stmt::For(node) => {
                // Check the opener before descending into its body.
                self.branch(start, depth, &node.body);
                self.suite(&node.orelse, depth + LEVEL);
            }
            // Async iteration follows the same loop policy.
            Stmt::AsyncFor(node) => {
                // Check the opener before descending into its body.
                self.branch(start, depth, &node.body);
                self.suite(&node.orelse, depth + LEVEL);
            }
            // Include the completion suite of a while loop.
            Stmt::While(node) => {
                // Check the opener before descending into its body.
                self.branch(start, depth, &node.body);
                self.suite(&node.orelse, depth + LEVEL);
            }
            // The match adds one level regardless of case count.
            Stmt::Match(node) => {
                // Report the match keyword once.
                self.report(start, depth);
                // Case bodies are parallel alternatives.
                for case in &node.cases {
                    // A case label adds no further depth.
                    self.suite(&case.body, depth + LEVEL);
                }
            }
            // A function owns a new control-flow root.
            Stmt::FunctionDef(node) => self.suite(&node.body, ROOT),
            // Async functions have independent bodies.
            Stmt::AsyncFunctionDef(node) => self.suite(&node.body, ROOT),
            // Class bodies start a distinct scope.
            Stmt::ClassDef(node) => self.suite(&node.body, ROOT),
            // Context management preserves the current depth.
            Stmt::With(node) => self.suite(&node.body, depth),
            // Asynchronous context entry adds no decision.
            Stmt::AsyncWith(node) => self.suite(&node.body, depth),
            // Exception paths retain the current depth.
            Stmt::Try(node) => self.try_suites(
                &node.body,
                &node.handlers,
                &node.orelse,
                &node.finalbody,
                depth,
            ),
            // Exception groups follow the ordinary handler policy.
            Stmt::TryStar(node) => self.try_suites(
                &node.body,
                &node.handlers,
                &node.orelse,
                &node.finalbody,
                depth,
            ),
            // Simple statements contain no additional suites.
            _ => {}
        }
    }

    fn branch(&mut self, start: usize, depth: usize, body: &[Stmt]) {
        self.report(start, depth);
        self.suite(body, depth + LEVEL);
    }

    fn report(&mut self, start: usize, depth: usize) {
        // Crossing the threshold once suffices for this path.
        if depth == self.limit {
            // Convert byte positions using the normalized parser input.
            self.lines.push(self.line_starts.line(start));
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
        // Inspect each exception handler independently.
        for ast::ExceptHandler::ExceptHandler(handler) in handlers {
            // A handler does not inherit depth from the try body.
            self.suite(&handler.body, depth);
        }
        self.suite(otherwise, depth);
        self.suite(finalbody, depth);
    }
}
#[cfg(test)]
mod test_support_for_check_nesting;
#[cfg(test)]
mod tests_for_branch;
#[cfg(test)]
mod tests_for_check_nesting;
#[cfg(test)]
mod tests_for_report;
#[cfg(test)]
mod tests_for_statement;
#[cfg(test)]
mod tests_for_suite;
#[cfg(test)]
mod tests_for_try_suites;
