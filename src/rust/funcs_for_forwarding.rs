//! theme: forwarding
//! Check a single direct forwarding call.

use std::collections::BTreeSet;
use std::path::Path;

use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Block, Expr, FnArg, Pat, Signature, Stmt};

use crate::{Diagnostic, Severity, general::LineReasons};

const RULE: u16 = 68;
const CODE: &str = "RUST_FORWARDING_FUNCTION";
const RECEIVER: &str = "self";
pub const FORWARDING_REQUIREMENT: &str = crate::rule_requirements::requirements(RULE);

pub(super) fn review<'a>(
    path: &'a Path,
    reasons: &LineReasons,
    item: &impl Spanned,
    signature: &Signature,
    body: &Block,
) -> Option<Diagnostic<'a>> {
    // Only pure forwarding needs review.
    if !forwards(signature, body) {
        // The body already does independent work.
        return None;
    }
    let line = item.span().start().line;
    let declaration = signature.span().start().line;
    // Accept a reason before attributes or directly above the signature.
    if reasons.contains(line, RULE) || reasons.contains(declaration, RULE) {
        // The local explanation applies only to this declaration.
        return None;
    }
    Some(Diagnostic {
        rule: CODE,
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
    // Reject multi-statement bodies before indexing any parameter names.
    let Some(result) = returned_expression(block) else {
        // A discarded result or an additional statement changes the contract.
        return false;
    };
    // Await forwards an asynchronous call's completed result.
    let result = match unparenthesized(result) {
        // Only unwrap an await in an async declaration.
        Expr::Await(wait) => {
            // Awaiting outside an async declaration is not a forwarding pattern.
            if signature.asyncness.is_none() {
                // Leave invalid async syntax to rustc.
                return false;
            }
            unparenthesized(&wait.base)
        }
        // Synchronous wrappers may still return a future unchanged.
        expression => expression,
    };
    let receiver;
    // Classify the call before allocating the binding index.
    let arguments = match result {
        // Calls through paths have no implicit receiver.
        Expr::Call(call) => {
            // Only a direct path identifies the callee without computation.
            if !matches!(unparenthesized(&call.func), Expr::Path(_)) {
                // A closure or factory call can add behavior.
                return false;
            }
            // The path itself is not a forwarded parameter.
            receiver = None;
            &call.args
        }
        // Method calls may consume a parameter as their receiver.
        Expr::MethodCall(call) => {
            // A computed receiver represents independent work.
            let Some(root) = receiver_root(&call.receiver) else {
                // Reject calls on computed values.
                return false;
            };
            receiver = binding_name(root);
            &call.args
        }
        // Other return expressions are not direct calls.
        _ => return false,
    };
    // Ignore variadics and parameters whose names cannot be tracked directly.
    let Some(mut parameters) = bindings(signature) else {
        // Incomplete binding evidence cannot prove forwarding.
        return false;
    };
    // A global receiver may not name a local parameter.
    if let Some(name) = receiver {
        // Consume a matching local exactly once.
        parameters.remove(&name);
    }
    // Each parameter is used exactly once as an argument or method receiver.
    arguments
        .iter()
        .all(|argument| binding_name(argument).is_some_and(|name| parameters.remove(&name)))
        && parameters.is_empty()
    // boring:reason[51] Receiver and arguments consume the same set until the final completeness check.
}

fn bindings(signature: &Signature) -> Option<BTreeSet<String>> {
    // Variadic arguments cannot be enumerated from the signature.
    if signature.variadic.is_some() {
        // No exact parameter set exists.
        return None;
    }
    // boring:reason[24] Index each named parameter once to verify reordered arguments without allowing duplicates.
    signature
        .inputs
        .iter()
        .map(|input| {
            // Receivers and ordinary arguments have different syntax.
            match input {
                // Include self even when its type is explicit.
                FnArg::Receiver(_) => Some(RECEIVER.into()),
                // Simple bindings preserve the argument value.
                FnArg::Typed(argument) => {
                    // Other patterns may extract or discard part of the input.
                    let Pat::Ident(binding) = argument.pat.as_ref() else {
                        // A direct binding is required.
                        return None;
                    };
                    (binding.by_ref.is_none() && binding.subpat.is_none())
                        .then(|| binding.ident.unraw().to_string())
                }
            }
        })
        .collect()
}

fn returned_expression(block: &Block) -> Option<&Expr> {
    // Exactly one expression statement may forward a result.
    let [Stmt::Expr(expression, semicolon)] = block.stmts.as_slice() else {
        // Helpers and side effects require additional statements.
        return None;
    };
    // Explicit return accepts a semicolon, a tail expression does not.
    match unparenthesized(expression) {
        // An explicit return may itself be parenthesized.
        Expr::Return(ret) => ret.expr.as_deref(),
        // The block returns its final expression.
        expression => semicolon.is_none().then_some(expression),
    }
}

fn unparenthesized(mut expression: &Expr) -> &Expr {
    // Grouping does not change argument identity.
    while let Expr::Paren(inner) = expression {
        // Peel one explicit layer at a time.
        expression = &inner.expr;
    }
    expression
}

fn binding_name(expression: &Expr) -> Option<String> {
    // Only a single unqualified name can denote a binding.
    let Expr::Path(path) = unparenthesized(expression) else {
        // Reject conversions and field projections in argument position.
        return None;
    };
    let ident = path.path.get_ident()?;
    path.qself.is_none().then(|| ident.unraw().to_string())
}

// A receiver can be a path or a field projection, such as self.pool.
// Calls, indexing and other computed receivers need more than direct forwarding.
fn receiver_root(mut expression: &Expr) -> Option<&Expr> {
    // Trace field projections without recursion.
    loop {
        // boring:reason[25] Each successive base is either another field, the root path or an unsupported computation.
        match unparenthesized(expression) {
            // Preserve the original receiver binding.
            Expr::Field(field) => expression = &field.base,
            // Stop at the first named base.
            path @ Expr::Path(_) => return Some(path),
            // Indexing or calling changes the receiver.
            _ => return None,
        }
    }
}
#[cfg(test)]
mod tests_for_binding_name;
#[cfg(test)]
mod tests_for_bindings;
#[cfg(test)]
mod tests_for_forwards;
#[cfg(test)]
mod tests_for_receiver_root;
#[cfg(test)]
mod tests_for_returned_expression;
#[cfg(test)]
mod tests_for_review;
#[cfg(test)]
mod tests_for_unparenthesized;
