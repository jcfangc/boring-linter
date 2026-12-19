use std::collections::BTreeSet;
use std::path::Path;

use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Lit, Pat};

use crate::{Diagnostic, Severity};

pub fn review_string_matches<'a>(
    path: &'a Path,
    source: &str,
    minimum: usize,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let file = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        minimum,
        findings: Vec::new(),
    };
    scan.visit_file(&file);
    Ok(scan.findings)
}

struct Scan<'a> {
    path: &'a Path,
    minimum: usize,
    findings: Vec<Diagnostic<'a>>,
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_expr_match(&mut self, expression: &'ast syn::ExprMatch) {
        let mut patterns = StringPatterns::default();
        for arm in expression.arms.iter().filter(|arm| arm.guard.is_none()) {
            patterns.visit_pat(&arm.pat);
        }
        if patterns.values.len() >= self.minimum {
            self.findings.push(Diagnostic {
                rule: "RUST_STRING_MATCH",
                path: self.path,
                line: expression.match_token.span().start().line,
                severity: Severity::Review,
                cause: format!("This match dispatches on {} distinct string literals.", patterns.values.len()),
                remedy: "Use an enum or typed constants if the strings represent a finite internal vocabulary.",
                exemption_reason: None,
            });
        }
        visit::visit_expr_match(self, expression);
    }
}

#[derive(Default)]
struct StringPatterns {
    values: BTreeSet<String>,
}

impl<'ast> Visit<'ast> for StringPatterns {
    fn visit_pat(&mut self, pattern: &'ast Pat) {
        if let Pat::Lit(literal) = pattern
            && let Lit::Str(value) = &literal.lit
        {
            self.values.insert(value.value());
        }
        visit::visit_pat(self, pattern);
    }

    // A match inside a constant has its own set of patterns.
    fn visit_expr_const(&mut self, _: &'ast syn::ExprConst) {}
    fn visit_expr(&mut self, _: &'ast syn::Expr) {}
}
