//! Assign distinct test modules to functions declared in one Rust module.
use super::{production, test_attribute};
use heck::ToSnakeCase;
use std::collections::BTreeMap;
use syn::visit::Visit;
use syn::{Attribute, Item, Signature, Type, ext::IdentExt, spanned::Spanned};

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
        return None;
    }
    let name = sig.ident.unraw().to_string();
    let stem = name.to_snake_case();
    Some(Function {
        module: format!("tests_for_{owner}{stem}"),
        name,
        line: sig.fn_token.span.start().line,
        first,
        wired: wired && super::active(attrs),
        unique: true,
    })
}

fn owner_name(ty: &Type) -> String {
    // Prefer the type as written at the impl site without resolving aliases.
    if let Type::Path(path) = ty
        && let Some(last) = path.path.segments.last()
    {
        return format!("{}_", last.ident.unraw().to_string().to_snake_case());
    }
    String::new()
}

#[derive(Default)]
struct Functions(Vec<Function>);

impl Functions {
    fn body(&mut self, function: Option<Function>, block: &syn::Block) {
        // Named local functions in a production body also require an independent decision.
        if let Some(f) = function {
            self.0.push(f);
            self.visit_block(block);
        }
    }
}

impl<'ast> Visit<'ast> for Functions {
    // Module traversal belongs to the Cargo graph, including inline children.
    fn visit_item_mod(&mut self, _: &'ast syn::ItemMod) {}

    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        self.body(
            declared(&f.sig, &f.attrs, f.span().start().line, "", true),
            &f.block,
        );
    }

    fn visit_item_impl(&mut self, i: &'ast syn::ItemImpl) {
        // Test-only implementations introduce no production methods.
        if !production(&i.attrs) {
            return;
        }
        let owner = owner_name(&i.self_ty);
        // Constants and associated types do not have methods to test.
        for f in i.items.iter().filter_map(impl_method) {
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
            return;
        }
        let owner = format!("{}_", t.ident.unraw().to_string().to_snake_case());
        // Only default bodies can be exercised without a separate implementation.
        for (f, body) in t.items.iter().filter_map(default_method) {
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
        return None;
    };
    Some(f)
}

fn default_method(item: &syn::TraitItem) -> Option<(&syn::TraitItemFn, &syn::Block)> {
    // A required method gains its obligation at the implementation site.
    let syn::TraitItem::Fn(f) = item else {
        return None;
    };
    Some((f, f.default.as_ref()?))
}

pub(in crate::rust) fn functions(items: &[Item]) -> Vec<Function> {
    let mut scan = Functions::default();
    // Resolve names locally so unrelated modules never compete for a test.
    for item in items {
        scan.visit_item(item);
    }
    let mut result = scan.0;
    let mut counts = BTreeMap::new();
    // Use a short name when there is only one possible owner.
    for f in &result {
        *counts.entry(f.name.to_snake_case()).or_insert(0) += 1;
    }
    let mut claims = BTreeMap::new();
    // Explicitly qualify colliding methods by their type.
    for f in &mut result {
        let short = f.name.to_snake_case();
        // Preserve the type prefix when two owners use the same method name.
        if counts[&short] == 1 {
            f.module = format!("tests_for_{short}");
        }
        *claims.entry(f.module.clone()).or_insert(0) += 1;
    }
    // A remaining collision cannot be settled by sharing one test declaration.
    for f in &mut result {
        f.unique = claims[&f.module] == 1;
    }
    result
}
