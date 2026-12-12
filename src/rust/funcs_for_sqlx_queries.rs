use std::path::Path;

use syn::visit::{self, Visit};
use syn::{Expr, Lit};

use crate::{Diagnostic, Severity};

pub fn review_static_runtime_queries<'a>(
    path: &'a Path,
    source: &str,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let file = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        findings: Vec::new(),
    };
    scan.visit_file(&file);
    Ok(scan.findings)
}

struct Scan<'a> {
    path: &'a Path,
    findings: Vec<Diagnostic<'a>>,
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let Some(name) = sqlx_query_function(&call.func)
            && let Some(Expr::Lit(literal)) = call.args.first().map(unparenthesized)
            && let Lit::Str(sql) = &literal.lit
        {
            self.findings.push(Diagnostic {
                rule: "SQLX_STATIC_RUNTIME_QUERY",
                path: self.path,
                line: sql.span().start().line,
                severity: Severity::Review,
                cause: format!("Runtime SQLx function {name} receives a string literal."),
                remedy: "Use a compile-time SQLx query macro when the database and query can be validated at build time.",
                exemption_reason: None,
            });
        }
        visit::visit_expr_call(self, call);
    }
}

fn sqlx_query_function(function: &Expr) -> Option<&syn::Ident> {
    let Expr::Path(function) = unparenthesized(function) else {
        return None;
    };
    if function.qself.is_some() || function.path.segments.len() != 2 {
        return None;
    }
    let root = function.path.segments.first()?;
    let name = &function.path.segments.last()?.ident;
    (root.ident == "sqlx" && (name == "query" || name == "query_as" || name == "query_scalar"))
        .then_some(name)
}

fn unparenthesized(mut expression: &Expr) -> &Expr {
    while let Expr::Paren(inner) = expression {
        expression = &inner.expr;
    }
    expression
}
