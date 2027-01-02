//! theme: sqlx_queries
//! Review explicit SQLx entry points and share inline SQL with the PostgreSQL checks.

// boring:reason[110] Keep literal extraction and the SQLx call classification on the same visitor to preserve argument offsets.
use std::path::Path;

use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, Lit, LitStr, Token};

use crate::{Diagnostic, Severity, general::LineReasons};

const STATIC_NUMBER: u16 = 16;
const UNCHECKED_NUMBER: u16 = 65;
const RUNTIME_NUMBER: u16 = 66;
const STATIC_CODE: &str = "SQLX_STATIC_RUNTIME_QUERY";
const UNCHECKED_CODE: &str = "SQLX_UNCHECKED_QUERY";
const RUNTIME_CODE: &str = "SQLX_RUNTIME_QUERY";
pub const STATIC_QUERY_REQUIREMENT: &str = crate::rule_requirements::requirements(STATIC_NUMBER);
pub const UNCHECKED_QUERY_REQUIREMENT: &str =
    crate::rule_requirements::requirements(UNCHECKED_NUMBER);
pub const RUNTIME_QUERY_REQUIREMENT: &str = crate::rule_requirements::requirements(RUNTIME_NUMBER);

// Keep the exemption key, diagnostic code and remedy together for each policy.
#[derive(Clone, Copy)]
struct Review {
    number: u16,
    code: &'static str,
    remedy: &'static str,
}

const STATIC_REVIEW: Review = Review {
    number: STATIC_NUMBER,
    code: STATIC_CODE,
    remedy: STATIC_QUERY_REQUIREMENT,
};
const UNCHECKED_REVIEW: Review = Review {
    number: UNCHECKED_NUMBER,
    code: UNCHECKED_CODE,
    remedy: UNCHECKED_QUERY_REQUIREMENT,
};
const RUNTIME_REVIEW: Review = Review {
    number: RUNTIME_NUMBER,
    code: RUNTIME_CODE,
    remedy: RUNTIME_QUERY_REQUIREMENT,
};

// The argument and the call may be on different lines with independent explanations.
struct Site {
    review: Review,
    name: String,
    call: usize,
    line: usize,
}

impl Site {
    fn diagnostic<'a>(&self, path: &'a Path, reasons: &LineReasons) -> Option<Diagnostic<'a>> {
        let Review {
            number,
            code,
            remedy,
        } = self.review;
        // An explanation can be attached to either anchor but must name this policy.
        if reasons.contains(self.call, number) || reasons.contains(self.line, number) {
            // SQL extraction remains independent of the caller's review decision.
            return None;
        }
        // Keep each message specific to the guarantee lost at the call.
        let cause = match number {
            // A known statement could be checked when the crate builds.
            STATIC_NUMBER => format!("sqlx::{} receives static SQL at runtime.", self.name),
            // Unchecked macros still validate SQL but skip part of the type checking.
            UNCHECKED_NUMBER => format!(
                "sqlx::{}! skips part of SQLx's compile-time type checking.",
                self.name
            ),
            // A builder or dynamic expression needs an explicit runtime rationale.
            RUNTIME_NUMBER => format!("sqlx::{} uses a runtime SQL interface.", self.name),
            // Only the three SQLx review policies construct sites.
            _ => unreachable!(),
        };
        Some(Diagnostic {
            rule: code,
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
    // Most Rust sources have no SQLx calls needing a policy decision.
    if scan.sites.is_empty() {
        // Avoid building the comment index when there are no review candidates.
        return Ok(Default::default());
    }
    // boring:reason[26] The lexer returns a line and text, while LineReasons reads the original source by line.
    let comments = super::line_comments(source).map(|(line, _)| line);
    let reasons = LineReasons::new(source, comments);
    // boring:reason[24] The public review result owns one diagnostic for each unexplained site.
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
    findings.retain(|item| item.rule == STATIC_CODE);
    Ok(findings)
    // boring:reason[51] Filter the original allocation in place immediately before handing it to the caller.
}

/// File paths are never SQL. Git discovery controls which .sql files are read.
// boring:reason[26] Preserve the public library format of line number and decoded SQL.
pub fn sqlx_literals(source: &str) -> syn::Result<Vec<(usize, String)>> {
    Ok(sqlx_sources(source)?.literals)
}

/// SQLx usage can be visible even without inline SQL, for example on a test attribute.
#[derive(Default)]
pub struct SqlxSources {
    pub used: bool,
    // boring:reason[26] The public extraction API exposes source lines alongside decoded SQL to downstream checks.
    pub literals: Vec<(usize, String)>,
    // Positions in literals originating from SQLx compile-time macros.
    pub macro_literals: Vec<usize>,
    // The static scanner cannot see the SQL in a runtime-built expression.
    pub opaque: bool,
    // boring:reason[26] Existing library consumers destructure the source line and reference before path resolution.
    pub external: Vec<(usize, SqlxFileReference)>,
}

// The compiler and SQLx use different directories to resolve relative file arguments.
pub enum SqlxFileReference {
    SourceRelative(String),
    CrateRelative(String),
}

pub fn sqlx_sources(source: &str) -> syn::Result<SqlxSources> {
    Ok(Scan::parse(source)?.sources)
}

// One syntax walk gathers policy sites and independent structural SQL evidence.
#[derive(Default)]
struct Scan {
    sites: Vec<Site>,
    sources: SqlxSources,
}

impl Scan {
    fn parse(source: &str) -> syn::Result<Self> {
        let mut scan = Self::default();
        // Explicit paths and imports always contain the SQLx crate spelling.
        if source.contains(SQLX) {
            // Parse only potential SQLx sources, preserving syntax errors for the caller.
            scan.visit_file(&syn::parse_file(source)?);
        }
        Ok(scan)
        // boring:reason[51] Each visit appends sites and source evidence until the file walk completes.
    }

    fn runtime(&mut self, call: &syn::ExprCall) {
        // Calls through variables or closures have no explicit SQLx path.
        let Expr::Path(function) = unparenthesized(&call.func) else {
            // Avoid inferring a runtime API from the argument alone.
            return;
        };
        // The first argument carries SQL for all supported runtime interfaces.
        let Some(argument) = call.args.first().map(unparenthesized) else {
            // No statement was supplied.
            return;
        };
        // Resolve only the documented SQLx entry points.
        let Some(RuntimeCall { name, api }) = sqlx_function(function) else {
            // Similar APIs from other crates provide no SQLx evidence.
            return;
        };
        let start = call.span().start().line;
        let line = argument.span().start().line;
        let sources = &mut self.sources;
        // A builder's initial fragment is not guaranteed to be a complete statement.
        let known = if api == RuntimeApi::Builder {
            // Never treat a partial builder prefix as executable SQL.
            false
        // Runtime calls can still provide a full statement for structural checks.
        } else if let Some(sql) = runtime_text(argument) {
            // boring:reason[26] Store the decoded statement with the argument line required by the public extraction API.
            sources.literals.push((line, sql));
            true
        // include_str resolves against the Rust source file.
        } else if let Some(path) = included_file(argument) {
            // Record the original spelling for resolution beside the calling Rust file.
            let reference = SqlxFileReference::SourceRelative(path);
            // boring:reason[26] The public external reference pairs its source line with the resolution mode.
            sources.external.push((line, reference));
            true
        // Constants, variables and composed expressions require evaluation outside this scan.
        } else {
            // Opaque SQL cannot supply structural evidence.
            false
        };
        sources.opaque |= !known;
        // Rule 16 applies only to static arguments of the query family.
        let site = if known && api == RuntimeApi::Query {
            // Accept the explanation next to a multiline SQL argument.
            Site {
                review: STATIC_REVIEW,
                name,
                call: start,
                line,
            }
        // Raw, dynamic and builder interfaces are reviewed at the call.
        } else {
            // An argument comment cannot explain the runtime API choice for these calls.
            Site {
                review: RUNTIME_REVIEW,
                name,
                call: start,
                line: start,
            }
        };
        self.sites.push(site);
    }

    fn query_macro(&mut self, mac: &syn::Macro) {
        let path = &mac.path;
        // Only two-component SQLx macro paths are explicit enough to classify.
        if path.segments.len() != QUALIFIED
            || path
                .segments
                .first()
                .is_none_or(|root| root.ident.unraw() != SQLX)
        {
            // Do not infer an imported macro from its final segment.
            return;
        }
        // Use the final identifier after checking the crate root and exact path length.
        let Some(segment) = path.segments.last() else {
            // An empty path carries no macro name.
            return;
        };
        let name = segment.ident.unraw().to_string();
        let checked = name.strip_suffix(UNCHECKED_SUFFIX).unwrap_or(&name);
        let file = FILES.contains(&checked);
        // SQLx also provides macros unrelated to queries.
        if !file && !INLINE.contains(&checked) {
            // Exclude migrations, test attributes and unknown macro names.
            return;
        }
        // Unchecked variants require an explanation even if the SQL cannot be decoded.
        if checked != name {
            // Attach the warning to the macro invocation independently of the SQL argument.
            let line = path.span().start().line;
            self.sites.push(Site {
                review: UNCHECKED_REVIEW,
                name: name.clone(),
                call: line,
                line,
            });
        }
        let typed = matches!(checked, TYPED | FILE_TYPED);
        // Unsupported syntax cannot prove the operation contains inspectable SQL.
        let Ok(expression) =
            mac.parse_body_with(|input: syn::parse::ParseStream<'_>| query_argument(input, typed))
        else {
            // Preserve incomplete evidence for callers checking SQL coverage.
            let sources = &mut self.sources;
            sources.opaque = true;
            return;
        };
        let expression = unparenthesized(&expression);
        let line = expression.span().start().line;
        let sources = &mut self.sources;
        // SQLx resolves query_file paths from the crate root.
        if file && let Some(path) = literal(expression) {
            // Preserve the filename until the owning Cargo package is known.
            let reference = SqlxFileReference::CrateRelative(path);
            // boring:reason[26] The public external reference pairs its source line with the resolution mode.
            sources.external.push((line, reference));
            return;
        }
        // Never reinterpret a computed filename as an inline SQL statement.
        if !file && let Some(sql) = macro_text(expression) {
            // Save the index before appending so runtime literals cannot shift the association.
            sources.macro_literals.push(sources.literals.len());
            // boring:reason[26] Structural checks consume this line and SQL through the public literal API.
            sources.literals.push((line, sql));
            return;
        }
        sources.opaque = true;
    }
}

fn query_argument(
    // boring:reason[50] syn provides a shared ParseBuffer through its ParseStream alias.
    input: syn::parse::ParseStream<'_>,
    typed: bool,
) -> syn::Result<Expr> {
    // Typed query macros take the result type before the SQL expression.
    if typed {
        // Parsing the type correctly handles commas within generic parameters.
        input.parse::<syn::Type>()?;
        input.parse::<Token![,]>()?;
    }
    let expression = input.parse::<Expr>()?;
    input.parse::<proc_macro2::TokenStream>()?;
    Ok(expression)
}

impl<'ast> Visit<'ast> for Scan {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        self.runtime(call);
        visit::visit_expr_call(self, call);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.query_macro(mac);
        visit::visit_macro(self, mac);
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        // A crate-qualified path can establish SQLx usage without a query call.
        if path.segments.len() >= QUALIFIED
            && path
                .segments
                .first()
                .is_some_and(|root| root.ident.unraw() == SQLX)
        {
            // Keep usage sticky across unrelated later paths.
            let sources = &mut self.sources;
            sources.used = true;
        }
        visit::visit_path(self, path);
    }

    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        let sources = &mut self.sources;
        sources.used |= item.ident.unraw() == SQLX;
        visit::visit_item_extern_crate(self, item);
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        let sources = &mut self.sources;
        sources.used |= imports_sqlx(&item.tree);
        visit::visit_item_use(self, item);
    }
}

const SQLX: &str = "sqlx";
const QUERY: &str = "query";
const TYPED: &str = "query_as";
const SCALAR: &str = "query_scalar";
const FILE_TYPED: &str = "query_file_as";
const INLINE: &[&str] = &[QUERY, TYPED, SCALAR];
const FILES: &[&str] = &["query_file", FILE_TYPED, "query_file_scalar"];
const WITH: &[&str] = &["query_with", "query_as_with", "query_scalar_with"];
const RAW: &str = "raw_sql";
const BUILDER: &str = "QueryBuilder";
const CONSTRUCTORS: &[&str] = &["new", "with_arguments"];
const UNCHECKED_SUFFIX: &str = "_unchecked";
const STANDARD: &[&str] = &["std", "core"];
const INCLUDE: &str = "include_str";
const CONCAT: &str = "concat";
const QUALIFIED: usize = 2;
const SINGLE: usize = 1;

fn imports_sqlx(tree: &syn::UseTree) -> bool {
    // Only the first component identifies an explicit crate import.
    match tree {
        // A submodule or glob rooted at SQLx establishes use.
        syn::UseTree::Path(root) => root.ident.unraw() == SQLX,
        // A bare crate import needs no additional path.
        syn::UseTree::Name(name) => name.ident.unraw() == SQLX,
        // The original crate name survives renaming.
        syn::UseTree::Rename(rename) => rename.ident.unraw() == SQLX,
        // Each root in a grouped import has its own origin.
        syn::UseTree::Group(group) => group.items.iter().any(imports_sqlx),
        // A glob without a known root cannot establish SQLx usage.
        syn::UseTree::Glob(_) => false,
    }
}

// A builder takes an initial fragment, while query and raw interfaces may take whole statements.
#[derive(Debug, PartialEq, Eq)]
enum RuntimeApi {
    Query,
    Raw,
    Builder,
}

// Preserve the exact API spelling for the diagnostic after classifying its argument.
struct RuntimeCall {
    name: String,
    api: RuntimeApi,
}

fn sqlx_function(function: &syn::ExprPath) -> Option<RuntimeCall> {
    let path = &function.path;
    let mut segments = path.segments.iter();
    // A qualified self type is supported only for inherent QueryBuilder constructors.
    let name = if let Some(owner) = &function.qself {
        // An explicit trait selects a different method and requires type resolution.
        if owner.as_token.is_some() || path.segments.len() != SINGLE {
            // Refuse to infer the declaring type from a trait name.
            return None;
        }
        let syn::Type::Path(ty) = super::funcs_for_named_results::unparenthesized(&owner.ty) else {
            // Only a named type can identify the SQLx builder.
            return None;
        };
        let ty_path = &ty.path;
        // The type must be exactly sqlx::QueryBuilder, with optional type arguments.
        if ty.qself.is_some()
            || ty_path.segments.len() != QUALIFIED
            || ty_path.segments.first()?.ident.unraw() != SQLX
            || ty_path.segments.last()?.ident.unraw() != BUILDER
        {
            // A similarly named type in another crate is unrelated.
            return None;
        }
        BUILDER.to_owned()
    // An ordinary function needs an explicit crate root.
    } else {
        // Imported aliases and bare function names have no reliable origin.
        if segments.next()?.ident.unraw() != SQLX {
            // Do not match by the last component alone.
            return None;
        }
        segments.next()?.ident.unraw().to_string()
    };
    // Free function names are terminal.
    if name != BUILDER && segments.next().is_some() {
        // Additional qualifiers would select a different symbol.
        return None;
    }
    // Raw SQL is always a runtime interface, even with a literal.
    if name == RAW {
        // Preserve complete raw statements for structural SQL checks.
        return Some(RuntimeCall {
            name,
            api: RuntimeApi::Raw,
        });
    }
    // Query variants accept the SQL argument directly.
    if name != BUILDER {
        // Unknown free functions have no established SQL semantics.
        return (INLINE.contains(&name.as_str()) || WITH.contains(&name.as_str())).then_some(
            RuntimeCall {
                name,
                api: RuntimeApi::Query,
            },
        );
    }
    let method = segments.next()?.ident.unraw().to_string();
    (segments.next().is_none() && CONSTRUCTORS.contains(&method.as_str())).then(|| RuntimeCall {
        name: format!("{BUILDER}::{method}"),
        api: RuntimeApi::Builder,
    })
    // boring:reason[51] Both spellings consume different prefixes before the same cursor verifies the terminal method.
}

fn builtin<'a>(expression: &'a Expr, expected: &str) -> Option<&'a syn::Macro> {
    // Restrict built-ins to macro invocations rather than similarly named functions.
    let Expr::Macro(expr) = expression else {
        // An arbitrary expression cannot be expanded here.
        return None;
    };
    let mac = &expr.mac;
    let path = &mac.path;
    let root = path.segments.first()?.ident.unraw();
    // Only a bare macro or its explicit standard-library path is recognized.
    let valid = path.segments.len() == SINGLE
        || (path.segments.len() == QUALIFIED && STANDARD.contains(&root.to_string().as_str()));
    (valid && path.segments.last()?.ident.unraw() == expected).then_some(mac)
}

fn included_file(expression: &Expr) -> Option<String> {
    let args = builtin(expression, INCLUDE)?
        .parse_body_with(Punctuated::<LitStr, Token![,]>::parse_terminated)
        .ok()?;
    (args.len() == SINGLE)
        .then(|| args.first().map(LitStr::value))
        .flatten()
}

fn runtime_text(expression: &Expr) -> Option<String> {
    // Concatenation is static only when every argument is a string literal.
    if let Some(mac) = builtin(expression, CONCAT) {
        // Do not turn a partial expansion into a complete SQL statement.
        let parts = mac
            .parse_body_with(Punctuated::<LitStr, Token![,]>::parse_terminated)
            .ok()?;
        // boring:reason[24] The SQL parser needs one contiguous statement formed from every literal fragment.
        return Some(parts.iter().map(LitStr::value).collect());
    }
    literal(expression)
}

fn macro_text(expression: &Expr) -> Option<String> {
    let expression = unparenthesized(expression);
    // SQLx accepts plus-separated strings only in its compile-time macro grammar.
    if let Expr::Binary(binary) = expression
        && matches!(binary.op, syn::BinOp::Add(_))
    {
        // Both halves must be known before exposing the combined text.
        let mut sql = macro_text(&binary.left)?;
        sql.push_str(&macro_text(&binary.right)?);
        return Some(sql);
        // boring:reason[51] Reuse the left allocation until the right fragment is appended and immediately returned.
    }
    literal(expression)
}

fn literal(expression: &Expr) -> Option<String> {
    // SQL text excludes byte strings and non-string literals.
    if let Expr::Lit(value) = expression
        && let Lit::Str(sql) = &value.lit
    {
        // Decode escapes with syn rather than stripping delimiters.
        return Some(sql.value());
    }
    None
}

fn unparenthesized(mut expression: &Expr) -> &Expr {
    // Parentheses do not change which function is called or what SQL it receives.
    while let Expr::Paren(inner) = expression {
        // Follow only transparent groups, never evaluate casts or operators.
        expression = &inner.expr;
    }
    expression
}

#[cfg(test)]
mod tests_for_builtin;

#[cfg(test)]
mod tests_for_diagnostic;

#[cfg(test)]
mod tests_for_imports_sqlx;

#[cfg(test)]
mod tests_for_included_file;

#[cfg(test)]
mod tests_for_literal;

#[cfg(test)]
mod tests_for_macro_text;

#[cfg(test)]
mod tests_for_parse;

#[cfg(test)]
mod tests_for_query_macro;

#[cfg(test)]
mod tests_for_review_sqlx_queries;

#[cfg(test)]
mod tests_for_review_static_runtime_queries;

#[cfg(test)]
mod tests_for_runtime;

#[cfg(test)]
mod tests_for_runtime_text;

#[cfg(test)]
mod tests_for_sqlx_function;

#[cfg(test)]
mod tests_for_sqlx_literals;

#[cfg(test)]
mod tests_for_sqlx_sources;

#[cfg(test)]
mod tests_for_unparenthesized;

#[cfg(test)]
mod tests_for_visit_expr_call;

#[cfg(test)]
mod tests_for_visit_item_extern_crate;

#[cfg(test)]
mod tests_for_visit_item_use;

#[cfg(test)]
mod tests_for_visit_macro;

#[cfg(test)]
mod tests_for_visit_path;

#[cfg(test)]
mod tests_for_query_argument;
