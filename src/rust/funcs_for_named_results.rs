//! theme: named_results
//! Recognize tuple payloads in Rust signatures after removing transparent type parentheses.

use std::path::Path;

use syn::ext::IdentExt;
use syn::visit::{self, Visit};
use syn::{GenericArgument, PathArguments, ReturnType, Signature, Type};

use crate::{Diagnostic, Severity};

const CODE: &str = "RUST_RESULT_TUPLE";
const REMEDY: &str = "Use a named type if the returned items form one business result.";
const MINIMUM: usize = 2;
const RESULT: &str = "Result";
const STD: &str = "std";
const CORE: &str = "core";
const MODULE: &str = "result";

pub fn check_result_tuples<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
    let file = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        // boring:reason[24] Return at most one result finding per signature before merging files.
        findings: Vec::new(),
        trait_implementation: false,
    };
    scan.visit_file(&file);
    Ok(scan.findings)
    // boring:reason[51] Nested declarations must finish before transferring the full file report.
}

// Track the current implementation so a trait contract is reported only at its declaration.
struct Scan<'a> {
    path: &'a Path,
    findings: Vec<Diagnostic<'a>>,
    trait_implementation: bool,
}

impl Scan<'_> {
    fn check_signature(&mut self, signature: &Signature) {
        // A missing return annotation implies unit.
        let ReturnType::Type(_, output) = &signature.output else {
            // No explicit result to check.
            return;
        };
        let payload = result_payload(output).unwrap_or(output);
        // Only a direct tuple or the success payload of Result qualifies.
        let Type::Tuple(tuple) = unparenthesized(payload) else {
            // Avoid inferring the shape of aliases.
            return;
        };
        // Exclude unit and singleton results.
        if tuple.elems.len() < MINIMUM {
            // There are no multiple positions to name.
            return;
        }
        let delimiters = tuple.paren_token;
        self.findings.push(Diagnostic {
            rule: CODE,
            path: self.path,
            line: delimiters.span.open().start().line,
            severity: Severity::Review,
            cause: format!(
                "Function {} returns a payload with {} positional items.",
                signature.ident,
                tuple.elems.len()
            ),
            remedy: REMEDY,
            exemption_reason: None,
        });
    }
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_item_fn(&mut self, function: &'ast syn::ItemFn) {
        self.check_signature(&function.sig);
        visit::visit_item_fn(self, function);
    }

    fn visit_item_impl(&mut self, implementation: &'ast syn::ItemImpl) {
        let outer = std::mem::replace(
            &mut self.trait_implementation,
            implementation.trait_.is_some(),
        );
        visit::visit_item_impl(self, implementation);
        self.trait_implementation = outer;
    }

    fn visit_trait_item_fn(&mut self, method: &'ast syn::TraitItemFn) {
        self.check_signature(&method.sig);
        visit::visit_trait_item_fn(self, method);
    }

    fn visit_impl_item_fn(&mut self, method: &'ast syn::ImplItemFn) {
        // Only inherent methods introduce their own contract.
        if !self.trait_implementation {
            // Continue into the method body in either case.
            self.check_signature(&method.sig);
        }
        visit::visit_impl_item_fn(self, method);
    }
}

pub(super) fn unparenthesized(mut ty: &Type) -> &Type {
    // Parentheses around a type do not change its shape.
    while let Type::Paren(inner) = ty {
        // Preserve singleton tuples, which have a trailing comma.
        ty = &inner.elem;
    }
    ty
}

fn result_payload(ty: &Type) -> Option<&Type> {
    // Only a named generic can carry Result arguments.
    let Type::Path(path) = unparenthesized(ty) else {
        // Direct tuples are handled by the caller.
        return None;
    };
    // Associated types are not standard library paths.
    if path.qself.is_some() {
        // No inference through trait projections.
        return None;
    }
    let name = &path.path;
    let mut segments = name.segments.iter().rev();
    let result = segments.next()?;
    // Check the final name before inspecting its namespace.
    if result.ident.unraw() != RESULT {
        // Other wrappers are outside this rule.
        return None;
    }
    // A bare Result or an exact std/core path is sufficient syntax evidence.
    if let Some(module) = segments.next() {
        // Qualified paths must have exactly two namespace components.
        let library = segments.next()?;
        let root = library.ident.unraw();
        // Reject arbitrary prefixes that happen to end in result::Result.
        if segments.next().is_some()
            || module.ident.unraw() != MODULE
            || (root != STD && root != CORE)
        {
            // The definition cannot be identified by this syntax.
            return None;
        }
    }
    // Without generic arguments there is no explicit success payload.
    let PathArguments::AngleBracketed(arguments) = &result.arguments else {
        // Leave the unresolved name alone.
        return None;
    };
    // Only the first type argument is the success channel.
    match arguments.args.first()? {
        // Preserve the original syntax and payload location.
        GenericArgument::Type(payload) => Some(payload),
        // Lifetimes and const arguments are not result types.
        _ => None,
    }
    // boring:reason[51] The same reverse cursor must verify the final type, its namespace and exhaustion.
}
#[cfg(test)]
mod test_support_for_check_result_tuples;
#[cfg(test)]
mod tests_for_check_result_tuples;
#[cfg(test)]
mod tests_for_check_signature;
#[cfg(test)]
mod tests_for_result_payload;
#[cfg(test)]
mod tests_for_unparenthesized;
#[cfg(test)]
mod tests_for_visit_impl_item_fn;
#[cfg(test)]
mod tests_for_visit_item_fn;
#[cfg(test)]
mod tests_for_visit_item_impl;
#[cfg(test)]
mod tests_for_visit_trait_item_fn;
