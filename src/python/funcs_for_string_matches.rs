//! theme: string_matches
//! Count distinct unguarded strings separately for every Python match.
use super::source_lines::{SourceLines, normalize};
use crate::{Diagnostic, Severity};
use rustpython_ast::Visitor;
use rustpython_parser::ast::{Constant, Expr, Pattern, Ranged, StmtMatch, Suite};
use rustpython_parser::{Parse, ParseError};
use std::collections::BTreeSet;
use std::path::Path;

const INPUT: &str = "<python source>";
const CODE: &str = "PYTHON_STRING_MATCH";
const REMEDY: &str =
    "Use an enum or typed constants if the strings represent a finite internal vocabulary.";

pub fn review_string_matches<'a>(
    path: &'a Path,
    source: &str,
    minimum: usize,
) -> Result<Vec<Diagnostic<'a>>, ParseError> {
    let source = normalize(source);
    let suite = Suite::parse(&source, INPUT)?;
    let mut scan = Scan {
        path,
        minimum,
        line_starts: SourceLines::new(&source),
        // boring:reason[24] Collect at most one finding per match for the file report.
        findings: Vec::new(),
    };
    // Let RustPython traverse functions, branches and exception handlers.
    for statement in suite {
        // Each root statement transfers its subtree to the visitor.
        scan.visit_stmt(statement);
    }
    Ok(scan.findings)
    // boring:reason[51] A file report includes every module statement and nested suite.
}

// Source offsets and the threshold remain constant across nested matches.
struct Scan<'a> {
    path: &'a Path,
    minimum: usize,
    line_starts: SourceLines,
    findings: Vec<Diagnostic<'a>>,
}

impl Visitor for Scan<'_> {
    // boring:reason[50] RustPython hands ownership of each match to the visitor.
    fn visit_stmt_match(&mut self, node: StmtMatch) {
        let count = {
            // boring:reason[24] Borrow one entry per distinct value until this match is counted, before visiting children.
            let mut values = BTreeSet::new();
            // Guarded alternatives cannot establish unconditional string dispatch.
            for case in node.cases.iter().filter(|case| case.guard.is_none()) {
                // Count alternatives across cases against the same set.
                collect_literals(&case.pattern, &mut values);
            }
            values.len()
        }; // boring:reason[51] Only the final count survives after comparing all eligible patterns.
        // The configured minimum is inclusive.
        if count >= self.minimum {
            // Use the match keyword even for multiline subjects.
            let offset = node.range().start().to_usize();
            self.findings.push(Diagnostic {
                rule: CODE,
                path: self.path,
                line: self.line_starts.line(offset),
                severity: Severity::Review,
                cause: format!("This match dispatches on {count} distinct string literals."),
                remedy: REMEDY,
                exemption_reason: None,
            });
        }
        // RustPython's default match-case visitor omits case bodies, including guarded ones.
        for statement in node.cases.into_iter().flat_map(|case| case.body) {
            // A nested match always starts a new vocabulary.
            self.visit_stmt(statement);
        }
    }
}

fn collect_literals<'a>(pattern: &'a Pattern, values: &mut BTreeSet<&'a str>) {
    // Inspect only patterns that test the subject itself.
    match pattern {
        // Python has already decoded string escapes.
        Pattern::MatchValue(node) => {
            // Exclude bytes, numeric constants and qualified names.
            if let Expr::Constant(value) = node.value.as_ref()
                && let Constant::Str(text) = &value.value
            {
                // Borrow the decoded value for this match.
                values.insert(text);
            }
        }
        // Every alternative can independently match the subject.
        Pattern::MatchOr(node) => {
            // A repeated alternative contributes only once.
            for alternative in &node.patterns {
                // Nested aliases still refer to the same subject.
                collect_literals(alternative, values);
            }
        }
        // A capture without a subpattern does not restrict the value.
        Pattern::MatchAs(node) => {
            // An alias around a literal preserves its test.
            if let Some(pattern) = node.pattern.as_deref() {
                // Follow the underlying test without counting the binding.
                collect_literals(pattern, values);
            }
        }
        // Mapping keys and fields of structured patterns test other values.
        _ => {}
    }
}
#[cfg(test)]
mod test_support_for_review_string_matches;
#[cfg(test)]
mod tests_for_collect_literals;
#[cfg(test)]
mod tests_for_review_string_matches;
#[cfg(test)]
mod tests_for_visit_stmt_match;
