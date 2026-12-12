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
        let mut values = BTreeSet::new();
        for arm in &expression.arms {
            if arm.guard.is_none() {
                collect_literal_patterns(&arm.pat, &mut values);
            }
        }
        if values.len() >= self.minimum {
            self.findings.push(Diagnostic {
                rule: "RUST_STRING_MATCH",
                path: self.path,
                line: expression.match_token.span().start().line,
                severity: Severity::Review,
                cause: format!("This match dispatches on {} distinct string literals.", values.len()),
                remedy: "Use an enum or typed constants if the strings represent a finite internal vocabulary.",
                exemption_reason: None,
            });
        }
        visit::visit_expr_match(self, expression);
    }
}

fn collect_literal_patterns(pattern: &Pat, values: &mut BTreeSet<String>) {
    match pattern {
        Pat::Lit(literal) => {
            if let Lit::Str(value) = &literal.lit {
                values.insert(value.value());
            }
        }
        Pat::Or(alternatives) => {
            for choice in &alternatives.cases {
                collect_literal_patterns(choice, values);
            }
        }
        Pat::Paren(parenthesized) => collect_literal_patterns(&parenthesized.pat, values),
        _ => {}
    }
}
