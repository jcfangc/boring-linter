use std::path::Path;

use syn::ext::IdentExt;
use syn::visit::{self, Visit};
use syn::{GenericArgument, PathArguments, ReturnType, Signature, Type};

use crate::{Diagnostic, Severity};

pub fn check_result_tuples<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
    let file = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        findings: Vec::new(),
        trait_implementation: false,
    };
    scan.visit_file(&file);
    Ok(scan.findings)
}

struct Scan<'a> {
    path: &'a Path,
    findings: Vec<Diagnostic<'a>>,
    trait_implementation: bool,
}

impl Scan<'_> {
    fn check_signature(&mut self, signature: &Signature) {
        let ReturnType::Type(_, output) = &signature.output else {
            return;
        };
        let payload = result_payload(output).unwrap_or(output);
        let Type::Tuple(tuple) = unparenthesized(payload) else {
            return;
        };
        if tuple.elems.len() < 2 {
            return;
        }
        self.findings.push(Diagnostic {
            rule: "RUST_RESULT_TUPLE",
            path: self.path,
            line: tuple.paren_token.span.open().start().line,
            severity: Severity::Review,
            cause: format!(
                "Function {} returns a payload with {} positional items.",
                signature.ident,
                tuple.elems.len()
            ),
            remedy: "Use a named type if the returned items form one business result.",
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
        if !self.trait_implementation {
            self.check_signature(&method.sig);
        }
        visit::visit_impl_item_fn(self, method);
    }
}

pub(super) fn unparenthesized(mut ty: &Type) -> &Type {
    while let Type::Paren(inner) = ty {
        ty = &inner.elem;
    }
    ty
}

fn result_payload(ty: &Type) -> Option<&Type> {
    let Type::Path(path) = unparenthesized(ty) else {
        return None;
    };
    if path.qself.is_some() {
        return None;
    }
    let segments: Vec<_> = path.path.segments.iter().collect();
    let result = match segments.as_slice() {
        [result] if result.ident.unraw() == "Result" => result,
        [library, module, result]
            if (library.ident.unraw() == "std" || library.ident.unraw() == "core")
                && module.ident.unraw() == "result"
                && result.ident.unraw() == "Result" =>
        {
            result
        }
        _ => return None,
    };
    let PathArguments::AngleBracketed(arguments) = &result.arguments else {
        return None;
    };
    match arguments.args.first()? {
        GenericArgument::Type(payload) => Some(payload),
        _ => None,
    }
}
