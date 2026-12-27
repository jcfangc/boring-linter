//! theme: module_paths
//! Keep Rust module names and their source locations in agreement.

use std::io;
use std::path::Path;

use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::visit::{self, Visit};
use syn::{Meta, Token};

use crate::{Diagnostic, Severity};

const PATH: &str = "path";
const CONDITIONAL: &str = "cfg_attr";
pub const MODULE_PATH_RULE: &str = "RUST_MODULE_PATH";
pub const MODULE_PATH_REQUIREMENT: &str = crate::rule_requirements::requirements(64);

pub fn check_module_paths<'a>(path: &'a Path, source: &str) -> io::Result<Vec<Diagnostic<'a>>> {
    // Every spelling of a path override includes this identifier.
    if !source.contains(PATH) {
        // boring:reason[24] The empty report satisfies the owned API without allocating storage.
        return Ok(Vec::new());
    }
    let file = syn::parse_file(source).map_err(io::Error::other)?;
    let mut scanner = ModulePaths {
        path,
        // boring:reason[24] Return one diagnostic for each override in this file.
        findings: Vec::new(),
    };
    scanner.visit_file(&file);
    Ok(scanner.findings)
    // boring:reason[51] All nested modules contribute to the same report before it is returned.
}

// Preserve the source path across nested attributes and modules.
struct ModulePaths<'a> {
    path: &'a Path,
    findings: Vec<Diagnostic<'a>>,
}

impl<'ast> Visit<'ast> for ModulePaths<'_> {
    fn visit_item_mod(&mut self, module: &'ast syn::ItemMod) {
        // Several attributes can independently redirect a module.
        for attr in &module.attrs {
            // Keep the declared module name throughout cfg_attr expansion.
            self.check(&module.ident, &attr.meta);
        }
        visit::visit_item_mod(self, module);
    }
}

impl ModulePaths<'_> {
    fn check(&mut self, module: &syn::Ident, meta: &Meta) {
        // Only standalone identifiers name these built-in attributes.
        let Some(name) = meta.path().get_ident() else {
            // Qualified tool attributes are outside this check.
            return;
        };
        // Raw identifiers have the same meaning as ordinary identifiers.
        if name.unraw() == PATH {
            // Report the actual override rather than the enclosing conditional.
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
        // Only cfg_attr expands its arguments into module attributes.
        if name.unraw() == CONDITIONAL
            && let Meta::List(list) = meta
            && let Ok(attrs) = list.parse_args_with(conditional_attributes)
        {
            // Examine every conditional attribute independently of the current target.
            for attr in attrs {
                // Nested cfg_attr can redirect the same module again.
                self.check(module, &attr);
            }
        }
    }
}

// The first argument is a configuration predicate, never a module attribute.
fn conditional_attributes(
    // boring:reason[50] ParseStream is a borrowed ParseBuffer passed by syn to the parser.
    input: ParseStream<'_>,
) -> syn::Result<syn::punctuated::Punctuated<Meta, Token![,]>> {
    // Stop at the first top-level comma.
    while !input.is_empty() && !input.peek(Token![,]) {
        // A token tree consumes an entire predicate group including nested commas.
        input.parse::<proc_macro2::TokenTree>()?;
    }
    input.parse::<Token![,]>()?;
    input.parse_terminated(Meta::parse, Token![,])
}
#[cfg(test)]
mod test_support_for_check_module_paths;
#[cfg(test)]
mod tests_for_check;
#[cfg(test)]
mod tests_for_check_module_paths;
#[cfg(test)]
mod tests_for_conditional_attributes;
#[cfg(test)]
mod tests_for_visit_item_mod;
