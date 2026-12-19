//! Check a single direct forwarding call.

use std::collections::BTreeSet;
use std::path::Path;

use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Block, Expr, FnArg, Pat, Signature, Stmt};

use crate::{Diagnostic, Severity, general::LineReasons};

pub const FORWARDING_REQUIREMENT: &str = crate::rule_requirements::requirements(68);

pub(super) fn review<'a>(
    path: &'a Path,
    reasons: &LineReasons,
    item: &impl Spanned,
    signature: &Signature,
    body: &Block,
) -> Option<Diagnostic<'a>> {
    if !forwards(signature, body) {
        return None;
    }
    let line = item.span().start().line;
    let declaration = signature.span().start().line;
    if reasons.contains(line, 68) || reasons.contains(declaration, 68) {
        return None;
    }
    Some(Diagnostic {
        rule: "RUST_FORWARDING_FUNCTION",
        path,
        line,
        severity: Severity::Review,
        cause: format!(
            "Function {} directly forwards its parameters to one call.",
            signature.ident
        ),
        remedy: FORWARDING_REQUIREMENT,
        exemption_reason: None,
    })
}

fn forwards(signature: &Signature, block: &Block) -> bool {
    let Some(mut parameters) = bindings(signature) else {
        return false;
    };
    let Some(result) = returned_expression(block) else {
        return false;
    };
    // Await forwards an asynchronous call's completed result.
    let result = match unparenthesized(result) {
        Expr::Await(wait) if signature.asyncness.is_some() => unparenthesized(&wait.base),
        expression => expression,
    };
    let arguments = match result {
        Expr::Call(call) if matches!(unparenthesized(&call.func), Expr::Path(_)) => &call.args,
        Expr::MethodCall(call) => {
            let Some(receiver) = receiver_root(&call.receiver) else {
                return false;
            };
            if let Some(name) = binding_name(receiver) {
                parameters.remove(&name);
            }
            &call.args
        }
        _ => return false,
    };
    // Each parameter is used exactly once as an argument or method receiver.
    arguments
        .iter()
        .all(|argument| binding_name(argument).is_some_and(|name| parameters.remove(&name)))
        && parameters.is_empty()
}

fn bindings(signature: &Signature) -> Option<BTreeSet<String>> {
    if signature.variadic.is_some() {
        return None;
    }
    signature
        .inputs
        .iter()
        .map(|input| match input {
            FnArg::Receiver(_) => Some("self".into()),
            FnArg::Typed(argument) => match argument.pat.as_ref() {
                Pat::Ident(binding) if binding.by_ref.is_none() && binding.subpat.is_none() => {
                    Some(binding.ident.unraw().to_string())
                }
                _ => None,
            },
        })
        .collect()
}

fn returned_expression(block: &Block) -> Option<&Expr> {
    let [Stmt::Expr(expression, semicolon)] = block.stmts.as_slice() else {
        return None;
    };
    match unparenthesized(expression) {
        Expr::Return(ret) => ret.expr.as_deref(),
        expression if semicolon.is_none() => Some(expression),
        _ => None,
    }
}

fn unparenthesized(mut expression: &Expr) -> &Expr {
    while let Expr::Paren(inner) = expression {
        expression = &inner.expr;
    }
    expression
}

fn binding_name(expression: &Expr) -> Option<String> {
    let Expr::Path(path) = unparenthesized(expression) else {
        return None;
    };
    let ident = path.path.get_ident()?;
    path.qself.is_none().then(|| ident.unraw().to_string())
}

// A receiver can be a path or a field projection, such as self.pool.
// Calls, indexing and other computed receivers need more than direct forwarding.
fn receiver_root(mut expression: &Expr) -> Option<&Expr> {
    loop {
        match unparenthesized(expression) {
            Expr::Field(field) => expression = &field.base,
            path @ Expr::Path(_) => return Some(path),
            _ => return None,
        }
    }
}
