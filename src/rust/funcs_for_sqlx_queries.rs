use std::path::Path;

use syn::ext::IdentExt;
use syn::visit::{self, Visit};
use syn::{Expr, Lit, LitStr};

use crate::{Diagnostic, Severity};

pub fn review_static_runtime_queries<'a>(
    path: &'a Path,
    source: &str,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let mut findings = Vec::new();
    let file = syn::parse_file(source)?;
    let mut scan = Scan {
        include_macros: false,
        record: |name: &syn::Ident, sql: &LitStr| {
            findings.push(Diagnostic {
                rule: "SQLX_STATIC_RUNTIME_QUERY",
                path,
                line: sql.span().start().line,
                severity: Severity::Review,
                cause: format!("Runtime SQLx function {name} receives a string literal."),
                remedy: "Use a compile-time SQLx query macro when the database and query can be validated at build time.",
                exemption_reason: None,
            });
        },
    };
    scan.visit_file(&file);
    Ok(findings)
}

/// Collect only literal SQL. File macros are covered by the selected SQL files.
pub fn sqlx_literals(source: &str) -> syn::Result<Vec<(usize, String)>> {
    let mut literals = Vec::new();
    if source.contains("sqlx") {
        let file = syn::parse_file(source)?;
        let mut scan = Scan {
            include_macros: true,
            record: |_: &syn::Ident, sql: &LitStr| {
                literals.push((sql.span().start().line, sql.value()));
            },
        };
        scan.visit_file(&file);
    }
    Ok(literals)
}

struct Scan<F> {
    include_macros: bool,
    record: F,
}

impl<'ast, F: FnMut(&syn::Ident, &LitStr)> Visit<'ast> for Scan<F> {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let Expr::Path(function) = unparenthesized(&call.func)
            && function.qself.is_none()
            && let Some(name) = query_name(&function.path)
            && let Some(Expr::Lit(literal)) = call.args.first().map(unparenthesized)
            && let Lit::Str(sql) = &literal.lit
        {
            (self.record)(name, sql);
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        if self.include_macros
            && let Some(name) = query_name(&mac.path)
        {
            let parse = |input: syn::parse::ParseStream<'_>| {
                if name.unraw() == "query_as" {
                    input.parse::<syn::Type>()?;
                    input.parse::<syn::Token![,]>()?;
                }
                let expression = input.parse::<Expr>()?;
                input.parse::<proc_macro2::TokenStream>()?;
                Ok(expression)
            };
            if let Ok(expression) = mac.parse_body_with(parse)
                && let Expr::Lit(literal) = unparenthesized(&expression)
                && let Lit::Str(sql) = &literal.lit
            {
                (self.record)(name, sql);
            }
        }
        visit::visit_macro(self, mac);
    }
}

fn query_name(path: &syn::Path) -> Option<&syn::Ident> {
    let mut parts = path.segments.iter();
    let root = parts.next()?;
    let name = &parts.next()?.ident;
    (parts.next().is_none()
        && root.ident.unraw() == "sqlx"
        && matches!(
            name.unraw().to_string().as_str(),
            "query" | "query_as" | "query_scalar"
        ))
    .then_some(name)
}

fn unparenthesized(mut expression: &Expr) -> &Expr {
    while let Expr::Paren(inner) = expression {
        expression = &inner.expr;
    }
    expression
}
