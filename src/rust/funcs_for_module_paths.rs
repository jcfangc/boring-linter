//! Keep Rust module names and their source locations in agreement.

use std::io;
use std::path::Path;

use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::visit::{self, Visit};
use syn::{Meta, Token};

use crate::{Diagnostic, Severity};

pub const MODULE_PATH_RULE: &str = "RUST_MODULE_PATH";
pub const MODULE_PATH_REQUIREMENT: &str =
    "Remove the path attribute. Use mod name; with name.rs and place child modules under name/.";

pub fn check_module_paths<'a>(path: &'a Path, source: &str) -> io::Result<Vec<Diagnostic<'a>>> {
    if !source.contains("path") {
        return Ok(Vec::new());
    }
    let file = syn::parse_file(source).map_err(io::Error::other)?;
    let mut scanner = ModulePaths {
        path,
        findings: Vec::new(),
    };
    scanner.visit_file(&file);
    Ok(scanner.findings)
}

struct ModulePaths<'a> {
    path: &'a Path,
    findings: Vec<Diagnostic<'a>>,
}

impl<'ast> Visit<'ast> for ModulePaths<'_> {
    fn visit_item_mod(&mut self, module: &'ast syn::ItemMod) {
        for attr in &module.attrs {
            self.check(&module.ident, &attr.meta);
        }
        visit::visit_item_mod(self, module);
    }
}

impl ModulePaths<'_> {
    fn check(&mut self, module: &syn::Ident, meta: &Meta) {
        let Some(name) = meta.path().get_ident() else {
            return;
        };
        if name.unraw() == "path" {
            self.findings.push(Diagnostic {
                rule: MODULE_PATH_RULE,
                path: self.path,
                line: name.span().start().line,
                severity: Severity::Error,
                cause: format!("Module {module} overrides Rust's default path."),
                remedy: MODULE_PATH_REQUIREMENT,
                exemption_reason: None,
            });
            return;
        }
        let Meta::List(list) = meta else { return };
        if name.unraw() != "cfg_attr" {
            return;
        }
        let Ok(attrs) = list.parse_args_with(conditional_attributes) else {
            return;
        };
        for attr in attrs {
            self.check(module, &attr);
        }
    }
}

// The first argument is a configuration predicate, never a module attribute.
fn conditional_attributes(
    input: ParseStream<'_>,
) -> syn::Result<syn::punctuated::Punctuated<Meta, Token![,]>> {
    while !input.is_empty() && !input.peek(Token![,]) {
        input.parse::<proc_macro2::TokenTree>()?;
    }
    input.parse::<Token![,]>()?;
    input.parse_terminated(Meta::parse, Token![,])
}
