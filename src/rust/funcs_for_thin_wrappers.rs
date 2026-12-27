//! theme: thin_wrappers
//! Review directly visible forwarding functions and single-field structures.

use std::path::Path;

use syn::visit::{self, Visit};

use super::{funcs_for_forwarding, funcs_for_single_field_structs};
use crate::{Diagnostic, general::LineReasons};

pub fn review_thin_wrappers<'a>(path: &'a Path, source: &str) -> syn::Result<Vec<Diagnostic<'a>>> {
    let file = syn::parse_file(source)?;
    let mut scan = Scan {
        path,
        reasons: LineReasons::new(
            source,
            super::line_comments(source).map(|comment| comment.0),
        ),
        // boring:reason[24] Return the combined findings in traversal order, bounded by declarations in this file.
        findings: Vec::new(),
    };
    scan.visit_file(&file);
    Ok(scan.findings)
    // boring:reason[51] The AST visitor must finish all nested items before yielding the report.
}

// Reuse the same source positions and reason index across both rules.
struct Scan<'a> {
    path: &'a Path,
    reasons: LineReasons,
    findings: Vec<Diagnostic<'a>>,
}

impl<'ast> Visit<'ast> for Scan<'_> {
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.findings.extend(funcs_for_forwarding::review(
            self.path,
            &self.reasons,
            item,
            &item.sig,
            &item.block,
        ));
        visit::visit_item_fn(self, item);
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.findings.extend(funcs_for_forwarding::review(
            self.path,
            &self.reasons,
            item,
            &item.sig,
            &item.block,
        ));
        visit::visit_impl_item_fn(self, item);
    }

    fn visit_trait_item_fn(&mut self, item: &'ast syn::TraitItemFn) {
        // A required trait method has no implementation to review.
        if let Some(body) = &item.default {
            // Default bodies follow the same forwarding policy as impl methods.
            self.findings.extend(funcs_for_forwarding::review(
                self.path,
                &self.reasons,
                item,
                &item.sig,
                body,
            ));
        }
        visit::visit_trait_item_fn(self, item);
    }

    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        self.findings.extend(funcs_for_single_field_structs::review(
            self.path,
            &self.reasons,
            item,
        ));
        visit::visit_item_struct(self, item);
    }
}
#[cfg(test)]
pub(super) mod test_support_for_review_thin_wrappers;
#[cfg(test)]
mod tests_for_review_thin_wrappers;
#[cfg(test)]
mod tests_for_visit_impl_item_fn;
#[cfg(test)]
mod tests_for_visit_item_fn;
#[cfg(test)]
mod tests_for_visit_item_struct;
#[cfg(test)]
mod tests_for_visit_trait_item_fn;
