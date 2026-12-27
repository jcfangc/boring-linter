//! theme: string_matches
//! Collect distinct literal patterns per Rust match without combining different match expressions.

use std::collections::BTreeSet;
use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Lit, Pat};

use crate::{Diagnostic, Severity};

const CODE: &str = "RUST_STRING_MATCH";
const REMEDY: &str =
    "Use an enum or typed constants if the strings represent a finite internal vocabulary.";

pub fn review_string_matches<'a>(
    path: &'a Path,
    source: &str,
    minimum: usize,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let file = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        minimum,
        // boring:reason[24] Return at most one finding per match in traversal order.
        findings: Vec::new(),
    };
    scan.visit_file(&file);
    Ok(scan.findings)
    // boring:reason[51] The complete report needs every match visited in this file.
}

// File context stays constant across independent match expressions.
struct Scan<'a> {
    path: &'a Path,
    minimum: usize,
    findings: Vec<Diagnostic<'a>>,
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_expr_match(&mut self, expression: &'ast syn::ExprMatch) {
        let count = {
            // Drop this set before visiting any nested match.
            let mut patterns = StringPatterns::default();
            // Count direct alternatives only when there is no guard.
            for arm in expression.arms.iter().filter(|arm| arm.guard.is_none()) {
                // Share the set across arms of this match only.
                patterns.visit_pat(&arm.pat);
            }
            patterns.values.len()
        }; // boring:reason[51] Release the distinct values as soon as all eligible arms are counted.
        // The minimum is an inclusive threshold.
        if count >= self.minimum {
            // Use the keyword position even if the subject spans several lines.
            self.findings.push(Diagnostic {
                rule: CODE,
                path: self.path,
                line: expression.match_token.span().start().line,
                severity: Severity::Review,
                cause: format!("This match dispatches on {count} distinct string literals."),
                remedy: REMEDY,
                exemption_reason: None,
            });
        }
        visit::visit_expr_match(self, expression);
    }
}

// boring:reason[69] A local visitor type lets us implement syn::Visit for the per-match set under Rust's orphan rules.
#[derive(Default)]
struct StringPatterns {
    // boring:reason[24] Deduplicate decoded strings across patterns within one expression.
    values: BTreeSet<String>,
}

impl<'ast> Visit<'ast> for StringPatterns {
    fn visit_pat(&mut self, pattern: &'ast Pat) {
        // Ignore non-string patterns while descending into their subpatterns.
        if let Pat::Lit(literal) = pattern
            && let Lit::Str(value) = &literal.lit
        {
            // Compare decoded values, not token spellings.
            self.values.insert(value.value());
        }
        visit::visit_pat(self, pattern);
    }

    // A match inside a constant has its own set of patterns.
    fn visit_expr_const(&mut self, _: &'ast syn::ExprConst) {}
    // Expressions embedded in a pattern may contain unrelated match arms.
    fn visit_expr(&mut self, _: &'ast syn::Expr) {}
}
#[cfg(test)]
mod test_support_for_review_string_matches;
#[cfg(test)]
mod tests_for_review_string_matches;
#[cfg(test)]
mod tests_for_visit_expr;
#[cfg(test)]
mod tests_for_visit_expr_const;
#[cfg(test)]
mod tests_for_visit_expr_match;
#[cfg(test)]
mod tests_for_visit_pat;
