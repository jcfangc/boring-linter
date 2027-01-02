//! theme: layout
//! Compare type owner files and child module declarations against their expected Rust layout.

use std::io;
use std::path::Path;

use heck::ToSnakeCase;
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::visit::Visit;
use syn::{Attribute, Item, Token};

use crate::{Diagnostic, Severity};

const RUST: &str = "rs";
const TYPE: &str = "type_";
const OWNER_RULE: &str = "RUST_TYPE_OWNER";
const OWNER_REMEDY: &str = "Place the corresponding top-level type in this file, or name the file type_<snake_case_name>.rs after its owner type.";
const SINGLE: usize = 1;
const FIRST_LINE: usize = 1;
const MOD_TOKEN: &str = "mod";
const TEST_PREFIX: &str = "tests_for_";
const IMPL_PREFIX: &str = "impls_for_";
const TEST: &str = "test";
const CFG: &str = "cfg";
const CFG_ATTR: &str = "cfg_attr";
const SEPARATOR: char = '_';

// Keep the rule and remedy paired when classifying an inline child.
struct ModulePolicy {
    rule: &'static str,
    cause: &'static str,
    remedy: &'static str,
}

const TEST_MODULE: ModulePolicy = ModulePolicy {
    rule: "RUST_TEST_MODULE",
    cause: "This test module is defined inline.",
    remedy: "Move the test body into its own child file and leave #[cfg(test)] mod tests_for_<function>; in the parent.",
};
const IMPL_MODULE: ModulePolicy = ModulePolicy {
    rule: "RUST_IMPL_MODULE",
    cause: "This implementation module is defined inline.",
    remedy: "Declare the implementation as an external owner module.",
};

fn expected_owner(path: &Path) -> Option<&str> {
    // Restrict both CLI selection and direct library calls to Rust source.
    if path.extension()? != RUST {
        // Documentation and backups may have the same stem.
        return None;
    }
    path.file_stem()?.to_str()?.strip_prefix(TYPE)
}

pub fn is_type_owner(path: &Path) -> bool {
    expected_owner(path).is_some()
}

// A single visitor preserves the declaration order across nested modules.
struct Layout<'a> {
    path: &'a Path,
    findings: Vec<Diagnostic<'a>>,
    direct_owner: bool,
}

impl<'ast> Visit<'ast> for Layout<'_> {
    fn visit_item_mod(&mut self, module: &'ast syn::ItemMod) {
        // A test may live in another inline namespace. Implementation placement is owner-local.
        let direct = self.direct_owner;
        self.findings
            .extend(check_inline_module(self.path, module).filter(|item| {
                // Keep the implementation policy confined to direct children of type files.
                direct || item.rule == TEST_MODULE.rule
            }));
        self.direct_owner = false;
        syn::visit::visit_item_mod(self, module);
        self.direct_owner = direct;
    }
}

pub fn check_owner_layout<'a>(path: &'a Path, source: &str) -> io::Result<Vec<Diagnostic<'a>>> {
    // The type and implementation rules never parse an unrelated host.
    if !is_type_owner(path) {
        // boring:reason[24] The empty result needs no storage.
        return Ok(Vec::new());
    }
    // Sibling test placement has its own all-Rust group.
    let mut rows = check_type_layout(path, source)?;
    rows.retain(|row| row.rule != TEST_MODULE.rule);
    Ok(rows)
    // boring:reason[51] Reuse the report allocation by removing test rows in place before delivery.
}

pub fn check_test_modules<'a>(path: &'a Path, source: &str) -> io::Result<Vec<Diagnostic<'a>>> {
    // Avoid parsing type files without module candidates a second time.
    if !source.contains(MOD_TOKEN) || !source.contains(TEST) {
        // boring:reason[24] No module or test token means no report allocation.
        return Ok(Vec::new());
    }
    // Keep only placement evidence regardless of the type owner's name.
    let mut rows = check_type_layout(path, source)?;
    rows.retain(|row| row.rule == TEST_MODULE.rule);
    Ok(rows)
    // boring:reason[51] Drop owner diagnostics in the original buffer before handing it to the rule group.
}

pub fn check_type_layout<'a>(path: &'a Path, source: &str) -> io::Result<Vec<Diagnostic<'a>>> {
    let expected = expected_owner(path);
    // An ordinary source needs both tokens for a test guard and a module declaration.
    if expected.is_none()
        && (path.extension().is_none_or(|ext| ext != RUST)
            || !source.contains(MOD_TOKEN)
            || !source.contains(TEST))
    {
        // boring:reason[24] No owner or possible test module requires an allocation.
        return Ok(Vec::new());
    }
    let file = syn::parse_file(source).map_err(io::Error::other)?;
    // Resolve the type name exclusively for an explicitly named owner.
    let mut layout = Layout {
        path,
        // boring:reason[24] Store at most one diagnostic per module plus the optional type name mismatch in source order.
        findings: Vec::new(),
        direct_owner: expected.is_some(),
    };
    // Test placement applies independently of the filename.
    if let Some(name) = expected {
        // An owner mismatch must precede any child diagnostics.
        layout.findings.extend(check_owner_name(path, name, &file));
    }
    layout.visit_file(&file);
    Ok(layout.findings)
    // boring:reason[51] The layout accumulates findings until the final nested test has been visited.
}

fn check_owner_name<'a>(
    path: &'a Path,
    expected: &str,
    file: &syn::File,
) -> Option<Diagnostic<'a>> {
    // Any top-level matching type establishes ownership.
    if file
        .items
        .iter()
        .filter_map(type_name)
        .any(|name| matches_owner_name(name, expected))
    {
        // A matching declaration needs no diagnostic.
        return None;
    }
    // An invocation may expand to the intended owner. Its expansion is
    // outside this source-level check, including include! and cfg-driven macros.
    if file
        .items
        .iter()
        .any(|item| matches!(item, Item::Macro(item) if item.ident.is_none()))
    {
        // An opaque macro invocation leaves ownership undecidable.
        return None;
    }
    Some(Diagnostic {
        rule: OWNER_RULE,
        path,
        line: FIRST_LINE,
        severity: Severity::Error,
        cause: format!("No top-level PascalCase type has the snake_case name {expected:?}."),
        remedy: OWNER_REMEDY,
        exemption_reason: None,
    })
}

fn check_inline_module<'a>(owner: &'a Path, module: &syn::ItemMod) -> Option<Diagnostic<'a>> {
    let body = module.content.as_ref()?;
    // Conditional attributes can change how this module is loaded.
    if module
        .attrs
        .iter()
        .any(|attr| attribute_named(attr, CFG_ATTR))
    {
        // Leave unresolved configuration to the compiler.
        return None;
    }
    let name = module.ident.unraw().to_string();
    // Check a simple test guard before inspecting test declarations.
    let policy = if has_simple_test_cfg(module)
        && (name.starts_with(TEST_PREFIX) || body.1.iter().any(is_direct_rust_test))
    {
        // Named test modules and direct native tests follow the same layout.
        &TEST_MODULE
    } else if name.starts_with(IMPL_PREFIX)
        && !module.attrs.iter().any(|attr| attribute_named(attr, CFG))
    {
        // Unconditional implementation modules belong in separate files.
        &IMPL_MODULE
    } else {
        // No source-level placement rule applies.
        return None;
    };
    Some(Diagnostic {
        rule: policy.rule,
        path: owner,
        line: module.ident.span().start().line,
        severity: Severity::Error,
        cause: policy.cause.into(),
        remedy: policy.remedy,
        exemption_reason: None,
    })
}

fn is_direct_rust_test(item: &Item) -> bool {
    // Ignore nested modules and non-function declarations.
    let Item::Fn(function) = item else {
        // Only functions can be direct native tests.
        return false;
    };
    function
        .attrs
        .iter()
        .any(|attr| attribute_named(attr, TEST) && matches!(attr.meta, syn::Meta::Path(_)))
}

fn attribute_named(attr: &Attribute, expected: &str) -> bool {
    attr.path()
        .get_ident()
        .is_some_and(|name| name.unraw() == expected)
}

fn has_simple_test_cfg(module: &syn::ItemMod) -> bool {
    let mut conditions = module
        .attrs
        .iter()
        .filter(|attr| attribute_named(attr, CFG));
    // A simple guard has exactly one cfg attribute.
    let Some(condition) = conditions.next() else {
        // An unguarded module is not test-only.
        return false;
    };
    conditions.next().is_none()
        && condition
            .parse_args_with(Punctuated::<syn::Ident, Token![,]>::parse_terminated)
            .is_ok_and(|names| {
                // The parser accepts a trailing comma without adding a second condition.
                names.len() == SINGLE && names.first().is_some_and(|name| name.unraw() == TEST)
            })
    // boring:reason[51] Consume up to two guards to distinguish one condition from several.
}

fn matches_owner_name(name: &syn::Ident, expected: &str) -> bool {
    let name = name.unraw().to_string();
    name.chars().next().is_some_and(char::is_uppercase)
        && !name.contains(SEPARATOR)
        && name.to_snake_case() == expected
}

fn type_name(item: &Item) -> Option<&syn::Ident> {
    // Only declarations that introduce a type name may own a file.
    match item {
        // Concrete record or tuple struct.
        Item::Struct(item) => Some(&item.ident),
        // The enumeration owns its variants.
        Item::Enum(item) => Some(&item.ident),
        // The union owns its overlapping fields.
        Item::Union(item) => Some(&item.ident),
        // Behavioral abstraction.
        Item::Trait(item) => Some(&item.ident),
        // Named trait composition.
        Item::TraitAlias(item) => Some(&item.ident),
        // Explicit type alias.
        Item::Type(item) => Some(&item.ident),
        // Uses, functions and implementations do not declare the owner.
        _ => None,
    }
}
#[cfg(test)]
mod tests_for_attribute_named;
#[cfg(test)]
mod tests_for_check_inline_module;
#[cfg(test)]
mod tests_for_check_owner_layout;
#[cfg(test)]
mod tests_for_check_owner_name;
#[cfg(test)]
mod tests_for_check_test_modules;
#[cfg(test)]
mod tests_for_check_type_layout;
#[cfg(test)]
mod tests_for_expected_owner;
#[cfg(test)]
mod tests_for_has_simple_test_cfg;
#[cfg(test)]
mod tests_for_is_direct_rust_test;
#[cfg(test)]
mod tests_for_is_type_owner;
#[cfg(test)]
mod tests_for_matches_owner_name;
#[cfg(test)]
mod tests_for_type_name;
#[cfg(test)]
mod tests_for_visit_item_mod;
