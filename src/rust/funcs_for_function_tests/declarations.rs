//! Assign distinct test modules to functions declared in one Rust module.
use super::{production, test_attribute};
use heck::ToSnakeCase;
use std::collections::BTreeMap;
use syn::visit::Visit;
use syn::{Attribute, Item, Signature, Type, ext::IdentExt, spanned::Spanned};

const FREE: &str = "";
const SINGLE: usize = 1;

// Keep both source anchors so an explanation may precede the attributes or the signature.
pub(in crate::rust) struct Function {
    pub name: String,
    pub module: String,
    pub line: usize,
    pub first: usize,
    pub wired: bool,
    pub unique: bool,
}

fn declared(
    sig: &Signature,
    attrs: &[Attribute],
    first: usize,
    owner: &str,
    wired: bool,
) -> Option<Function> {
    // Tests and declarations exclusive to test builds do not create recursive obligations.
    if !production(attrs) || attrs.iter().any(test_attribute) {
        // Do not scan helper bodies for nested production functions.
        return None;
    }
    let name = sig.ident.unraw().to_string();
    let stem = name.to_snake_case();
    let keyword = &sig.fn_token;
    Some(Function {
        module: format!("tests_for_{owner}{stem}"),
        name,
        line: keyword.span.start().line,
        first,
        wired: wired && super::active(attrs),
        unique: true,
    })
}

fn owner_name(ty: &Type) -> String {
    // Prefer the type as written at the impl site without resolving aliases.
    let Type::Path(ty) = ty else {
        // Anonymous structural types have no identifier to use as an owner.
        return String::new();
    };
    let path = &ty.path;
    // The final segment identifies the implemented type within the declaring module.
    if let Some(last) = path.segments.last() {
        // Join the normalized owner with the method name only when disambiguation is needed.
        return format!("{}_", last.ident.unraw().to_string().to_snake_case());
    }
    String::new()
}

// Descendants inherit test-build availability only while visiting their enclosing function.
#[derive(Default)]
struct Functions {
    declarations: Vec<Function>,
    unwired: bool,
}

impl Functions {
    fn body(
        &mut self,
        // boring:reason[50] Move the constructed function directly into the declaration list without cloning its names.
        function: Option<Function>,
        block: &syn::Block,
    ) {
        // Named local functions in a production body also require an independent decision.
        if let Some(mut f) = function {
            // A test for a nested function cannot reach a body excluded from the test build.
            f.wired &= !self.unwired;
            let parent = self.unwired;
            self.unwired = !f.wired;
            self.declarations.push(f);
            self.visit_block(block);
            self.unwired = parent;
            // boring:reason[51] Inherited visibility must be applied before moving the declaration into the shared list.
        }
    }
}

impl<'ast> Visit<'ast> for Functions {
    // Module traversal belongs to the Cargo graph, including inline children.
    fn visit_item_mod(&mut self, _: &'ast syn::ItemMod) {}

    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.body(
            declared(&f.sig, &f.attrs, f.span().start().line, FREE, true),
            &f.block,
        );
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        // Test-only implementations introduce no production methods.
        if !production(&i.attrs) {
            // The entire implementation is absent from production.
            return;
        }
        let owner = owner_name(&i.self_ty);
        // Constants and associated types do not have methods to test.
        for f in i.items.iter().filter_map(impl_method) {
            // Descend into executable bodies while preserving their owner for disambiguation.
            self.body(
                declared(
                    &f.sig,
                    &f.attrs,
                    f.span().start().line,
                    &owner,
                    super::active(&i.attrs),
                ),
                &f.block,
            );
        }
    }

    fn visit_item_trait(&mut self, t: &'ast syn::ItemTrait) {
        // A test-only trait cannot impose production obligations.
        if !production(&t.attrs) {
            // No default body can be reached through this trait in production.
            return;
        }
        let owner = format!("{}_", t.ident.unraw().to_string().to_snake_case());
        // Only default bodies can be exercised without a separate implementation.
        for DefaultMethod { function: f, body } in t.items.iter().filter_map(default_method) {
            // Descend into executable bodies while preserving their owner for disambiguation.
            self.body(
                declared(
                    &f.sig,
                    &f.attrs,
                    f.span().start().line,
                    &owner,
                    super::active(&t.attrs),
                ),
                body,
            );
        }
    }
}

fn impl_method(item: &syn::ImplItem) -> Option<&syn::ImplItemFn> {
    // Only method definitions carry an executable body.
    let syn::ImplItem::Fn(f) = item else {
        // Associated constants and types have no method body.
        return None;
    };
    Some(f)
}

// Keep the signature and its guaranteed implementation together during traversal.
struct DefaultMethod<'a> {
    function: &'a syn::TraitItemFn,
    body: &'a syn::Block,
}

fn default_method(item: &syn::TraitItem) -> Option<DefaultMethod<'_>> {
    // A required method gains its obligation at the implementation site.
    let syn::TraitItem::Fn(f) = item else {
        // Associated items do not create callable obligations.
        return None;
    };
    Some(DefaultMethod {
        function: f,
        body: f.default.as_ref()?,
    })
}

pub(in crate::rust) fn functions(items: &[Item]) -> Vec<Function> {
    let mut result = {
        // Start each declaring module with independent ownership and visibility.
        let mut scan = Functions::default();
        // Resolve names locally so unrelated modules never compete for a test.
        for item in items {
            // Collect all nested executable declarations before computing collisions.
            scan.visit_item(item);
        }
        scan.declarations
        // boring:reason[51] A single visitor accumulates every sibling before releasing its declaration list.
    };
    // boring:reason[24] Store at most one short stem per declaration to detect collisions before assigning names.
    let mut counts = BTreeMap::<String, usize>::new();
    // Preserve short names when there is only one matching declaration.
    for f in &result {
        // Compare normalized forms because distinct spellings can map to the same module.
        *counts.entry(f.name.to_snake_case()).or_default() += SINGLE;
    }
    // boring:reason[24] Count final names once per module to catch collisions between qualified and free functions.
    let mut claims = BTreeMap::<String, usize>::new();
    // Keep the qualified spelling for methods sharing a stem.
    for f in &mut result {
        // A unique stem needs no owner prefix.
        let short = f.name.to_snake_case();
        // boring:reason[25] Only the complete sibling index establishes whether qualification is necessary.
        if counts[&short] == SINGLE {
            // Prefer the short public convention when the match is unique.
            f.module = format!("tests_for_{short}");
        }
        *claims.entry(f.module.clone()).or_default() += SINGLE;
    }
    // A remaining collision cannot be settled by sharing one test declaration.
    for f in &mut result {
        // Mark all claimants, including the first one encountered.
        f.unique = claims[&f.module] == SINGLE;
    }
    result
    // boring:reason[51] Final uniqueness depends on all normalized names and must be written before returning the list.
}

#[cfg(test)]
mod tests_for_body;

#[cfg(test)]
mod tests_for_declared;

#[cfg(test)]
mod tests_for_default_method;

#[cfg(test)]
mod tests_for_functions;

#[cfg(test)]
mod tests_for_impl_method;

#[cfg(test)]
mod tests_for_owner_name;

#[cfg(test)]
mod tests_for_visit_item_fn;

#[cfg(test)]
mod tests_for_visit_item_impl;

#[cfg(test)]
mod tests_for_visit_item_mod;

#[cfg(test)]
mod tests_for_visit_item_trait;
