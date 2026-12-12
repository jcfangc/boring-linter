use std::path::Path;

use syn::visit::{self, Visit};

use crate::{Diagnostic, Severity};

pub fn check_any_types<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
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

impl Scan<'_> {
    fn check_path(&mut self, path: &syn::Path) {
        let mut segments = path.segments.iter();
        let (Some(library), Some(module), Some(ty), None) = (
            segments.next(),
            segments.next(),
            segments.next(),
            segments.next(),
        ) else {
            return;
        };
        if (library.ident == "std" || library.ident == "core")
            && module.ident == "any"
            && ty.ident == "Any"
            && path
                .segments
                .iter()
                .all(|segment| segment.arguments.is_empty())
        {
            self.findings.push(Diagnostic {
                rule: "RUST_ANY_TYPE",
                path: self.path,
                line: library.ident.span().start().line,
                severity: Severity::Review,
                cause: format!("This type explicitly refers to {}::any::Any.", library.ident),
                remedy: "Use a concrete type where possible. At a data boundary, verify that the value is validated and narrowed before use.",
                exemption_reason: None,
            });
        }
    }
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_trait_bound(&mut self, bound: &'ast syn::TraitBound) {
        self.check_path(&bound.path);
        visit::visit_trait_bound(self, bound);
    }

    fn visit_type_path(&mut self, ty: &'ast syn::TypePath) {
        if ty.qself.is_none() {
            self.check_path(&ty.path);
        }
        visit::visit_type_path(self, ty);
    }
}
