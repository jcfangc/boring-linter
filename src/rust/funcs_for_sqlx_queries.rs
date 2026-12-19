//! Review explicit SQLx entry points and share inline SQL with the PostgreSQL checks.
use std::path::Path;

use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, Lit, LitStr, Token};

use crate::{Diagnostic, Severity, general::LineReasons};

pub const STATIC_QUERY_REQUIREMENT: &str = "Prefer a checked SQLx query! or query_file! family macro. Explain why this static SQL needs a runtime call with boring:reason[16].";
pub const UNCHECKED_QUERY_REQUIREMENT: &str = "Use the checked SQLx macro or explain why reduced type checking is required with boring:reason[65].";
pub const RUNTIME_QUERY_REQUIREMENT: &str = "Prefer a checked SQLx query macro. Explain why SQL must be built or supplied at runtime with boring:reason[66].";

enum Review {
    Static,
    Unchecked,
    Runtime,
}

struct Site {
    review: Review,
    name: String,
    call: usize,
    line: usize,
}

impl Site {
    fn diagnostic<'a>(self, path: &'a Path, reasons: &LineReasons) -> Option<Diagnostic<'a>> {
        let (number, rule, remedy, cause) = match self.review {
            Review::Static => (
                16,
                "SQLX_STATIC_RUNTIME_QUERY",
                STATIC_QUERY_REQUIREMENT,
                format!("sqlx::{} receives static SQL at runtime.", self.name),
            ),
            Review::Unchecked => (
                65,
                "SQLX_UNCHECKED_QUERY",
                UNCHECKED_QUERY_REQUIREMENT,
                format!(
                    "sqlx::{}! skips part of SQLx's compile-time type checking.",
                    self.name
                ),
            ),
            Review::Runtime => (
                66,
                "SQLX_RUNTIME_QUERY",
                RUNTIME_QUERY_REQUIREMENT,
                format!("sqlx::{} uses a runtime SQL interface.", self.name),
            ),
        };
        if reasons.contains(self.call, number) || reasons.contains(self.line, number) {
            return None;
        }
        Some(Diagnostic {
            rule,
            path,
            line: self.line,
            severity: Severity::Review,
            cause,
            remedy,
            exemption_reason: None,
        })
    }
}

pub fn review_sqlx_queries<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
    let scan = Scan::parse(source)?;
    if scan.sites.is_empty() {
        return Ok(Vec::new());
    }
    let reasons = LineReasons::new(source, super::line_comments(source).map(|(line, _)| line));
    Ok(scan
        .sites
        .into_iter()
        .filter_map(|site| site.diagnostic(path, &reasons))
        .collect())
}

// Keep the original library entry point scoped to rule 16.
pub fn review_static_runtime_queries<'a>(
    path: &'a Path,
    source: &str,
) -> syn::Result<Vec<Diagnostic<'a>>> {
    let mut findings = review_sqlx_queries(path, source)?;
    findings.retain(|item| item.rule == "SQLX_STATIC_RUNTIME_QUERY");
    Ok(findings)
}

/// File paths are never SQL. Git discovery controls which .sql files are read.
pub fn sqlx_literals(source: &str) -> syn::Result<Vec<(usize, String)>> {
    Ok(Scan::parse(source)?.literals)
}

#[derive(Default)]
struct Scan {
    sites: Vec<Site>,
    literals: Vec<(usize, String)>,
}

impl Scan {
    fn parse(source: &str) -> syn::Result<Self> {
        let mut scan = Self::default();
        if source.contains("sqlx") {
            scan.visit_file(&syn::parse_file(source)?);
        }
        Ok(scan)
    }

    fn runtime(&mut self, call: &syn::ExprCall) {
        let Expr::Path(function) = unparenthesized(&call.func) else {
            return;
        };
        let Some(argument) = call.args.first().map(unparenthesized) else {
            return;
        };
        if function.qself.is_some() {
            return;
        }
        let Some((name, api)) = sqlx_function(&function.path) else {
            return;
        };
        let start = call.span().start().line;
        // A builder's initial fragment need not be a complete statement.
        let text = match api {
            RuntimeApi::Builder => None,
            RuntimeApi::Query | RuntimeApi::Raw => runtime_text(argument),
        };
        let sql_line = argument.span().start().line;
        let (review, line) =
            if matches!(api, RuntimeApi::Query) && (text.is_some() || included_file(argument)) {
                (Review::Static, sql_line)
            } else {
                (Review::Runtime, start)
            };
        if let Some(sql) = text {
            self.literals.push((sql_line, sql));
        }
        self.sites.push(Site {
            review,
            name,
            call: start,
            line,
        });
    }

    fn query_macro(&mut self, mac: &syn::Macro) {
        let mut parts = mac.path.segments.iter();
        let (Some(root), Some(name), None) = (parts.next(), parts.next(), parts.next()) else {
            return;
        };
        if root.ident.unraw() != "sqlx" {
            return;
        }
        let name = name.ident.unraw().to_string();
        let checked = name.strip_suffix("_unchecked").unwrap_or(&name);
        let file = match checked {
            "query" | "query_as" | "query_scalar" => false,
            "query_file" | "query_file_as" | "query_file_scalar" => true,
            _ => return,
        };
        if checked != name {
            let line = mac.path.span().start().line;
            self.sites.push(Site {
                review: Review::Unchecked,
                name: name.clone(),
                call: line,
                line,
            });
        }
        if file {
            return;
        }
        // query_as! has one leading result type. Bind arguments are not SQL.
        let parse = |input: syn::parse::ParseStream<'_>| {
            if checked == "query_as" {
                input.parse::<syn::Type>()?;
                input.parse::<Token![,]>()?;
            }
            let expression = input.parse::<Expr>()?;
            input.parse::<proc_macro2::TokenStream>()?;
            Ok(expression)
        };
        if let Ok(expression) = mac.parse_body_with(parse)
            && let Some(sql) = macro_text(&expression)
        {
            self.literals
                .push((unparenthesized(&expression).span().start().line, sql));
        }
    }
}

impl<'ast> Visit<'ast> for Scan {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        self.runtime(call);
        visit::visit_expr_call(self, call);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.query_macro(mac);
    }
}

enum RuntimeApi {
    Query,
    Raw,
    Builder,
}

// Only match explicit paths. A bare query() can belong to a different library.
fn sqlx_function(path: &syn::Path) -> Option<(String, RuntimeApi)> {
    let mut parts = path.segments.iter();
    if parts.next()?.ident.unraw() != "sqlx" {
        return None;
    }
    let mut name = parts.next()?.ident.unraw().to_string();
    let api = match name.as_str() {
        "query" | "query_as" | "query_scalar" | "query_with" | "query_as_with"
        | "query_scalar_with" => RuntimeApi::Query,
        "raw_sql" => RuntimeApi::Raw,
        "QueryBuilder" => {
            let method = parts.next()?.ident.unraw().to_string();
            match method.as_str() {
                "new" | "with_arguments" => name = format!("QueryBuilder::{method}"),
                _ => return None,
            }
            RuntimeApi::Builder
        }
        _ => return None,
    };
    parts.next().is_none().then_some((name, api))
}

fn builtin<'a>(expression: &'a Expr, expected: &str) -> Option<&'a syn::Macro> {
    let Expr::Macro(expr) = expression else {
        return None;
    };
    let mut parts = expr.mac.path.segments.iter();
    let root = parts.next()?.ident.unraw();
    let name = match parts.next() {
        None => root,
        Some(item) if root == "std" || root == "core" => item.ident.unraw(),
        _ => return None,
    };
    (name == expected && parts.next().is_none()).then_some(&expr.mac)
}

fn included_file(expression: &Expr) -> bool {
    builtin(expression, "include_str").is_some_and(|mac| {
        mac.parse_body_with(Punctuated::<LitStr, Token![,]>::parse_terminated)
            .is_ok_and(|args| args.len() == 1)
    })
}

fn runtime_text(expression: &Expr) -> Option<String> {
    if let Some(mac) = builtin(expression, "concat") {
        let parts = mac
            .parse_body_with(Punctuated::<LitStr, Token![,]>::parse_terminated)
            .ok()?;
        return Some(parts.iter().map(LitStr::value).collect());
    }
    literal(expression)
}

// SQLx macros also accept a sequence of string literals joined with +.
fn macro_text(expression: &Expr) -> Option<String> {
    let expression = unparenthesized(expression);
    if let Expr::Binary(binary) = expression
        && matches!(binary.op, syn::BinOp::Add(_))
    {
        let mut sql = macro_text(&binary.left)?;
        sql.push_str(&macro_text(&binary.right)?);
        return Some(sql);
    }
    literal(expression)
}

fn literal(expression: &Expr) -> Option<String> {
    if let Expr::Lit(value) = expression
        && let Lit::Str(sql) = &value.lit
    {
        return Some(sql.value());
    }
    None
}

fn unparenthesized(mut expression: &Expr) -> &Expr {
    while let Expr::Paren(inner) = expression {
        expression = &inner.expr;
    }
    expression
}
