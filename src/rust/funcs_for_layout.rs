use std::io;
use std::path::Path;

use heck::ToSnakeCase;
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::{Attribute, Item, Token};

use crate::{Diagnostic, Severity};

pub fn is_type_owner(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "rs")
        && path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| stem.starts_with("type_"))
}

pub fn check_type_layout<'a>(path: &'a Path, source: &str) -> io::Result<Vec<Diagnostic<'a>>> {
    let Some(expected) = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(|stem| stem.strip_prefix("type_"))
    else {
        return Ok(Vec::new());
    };
    let file = syn::parse_file(source).map_err(io::Error::other)?;
    let mut findings: Vec<_> = check_owner_name(path, expected, &file)
        .into_iter()
        .collect();
    check_inline_modules(path, &file, &mut findings);
    Ok(findings)
}

fn check_owner_name<'a>(
    path: &'a Path,
    expected: &str,
    file: &syn::File,
) -> Option<Diagnostic<'a>> {
    if file
        .items
        .iter()
        .filter_map(type_name)
        .any(|name| matches_owner_name(name, expected))
    {
        return None;
    }
    // An invocation may expand to the intended owner. Its expansion is
    // outside this source-level check, including include! and cfg-driven macros.
    if file
        .items
        .iter()
        .any(|item| matches!(item, Item::Macro(item) if item.ident.is_none()))
    {
        return None;
    }
    Some(Diagnostic {
        rule: "RUST_TYPE_OWNER",
        path,
        line: 1,
        severity: Severity::Error,
        cause: format!("No top-level PascalCase type has the snake_case name {expected:?}."),
        remedy: "Place the corresponding top-level type in this file, or name the file type_<snake_case_name>.rs after its owner type.",
        exemption_reason: None,
    })
}

fn check_inline_modules<'a>(owner: &'a Path, file: &syn::File, findings: &mut Vec<Diagnostic<'a>>) {
    for item in &file.items {
        let Item::Mod(module) = item else { continue };
        let Some((_, items)) = &module.content else {
            continue;
        };
        if module
            .attrs
            .iter()
            .any(|attr| attribute_named(attr, "cfg_attr"))
        {
            continue;
        }
        let name = module.ident.unraw().to_string();
        let is_test = has_simple_test_cfg(module)
            && (name.starts_with("tests_for_") || items.iter().any(is_direct_rust_test));
        let is_impl = name.starts_with("impls_for_")
            && !module.attrs.iter().any(|attr| attribute_named(attr, "cfg"));
        let (rule, kind, remedy) = match (is_test, is_impl) {
            (true, _) => (
                "RUST_TEST_MODULE",
                "test",
                "Declare the tests as an external owner module named tests_for_<behavior>.",
            ),
            (_, true) => (
                "RUST_IMPL_MODULE",
                "implementation",
                "Declare the implementation as an external owner module.",
            ),
            _ => continue,
        };
        findings.push(Diagnostic {
            rule,
            path: owner,
            line: module.ident.span().start().line,
            severity: Severity::Error,
            cause: format!("This {kind} module is defined inline."),
            remedy,
            exemption_reason: None,
        });
    }
}

fn is_direct_rust_test(item: &Item) -> bool {
    let Item::Fn(function) = item else {
        return false;
    };
    function
        .attrs
        .iter()
        .any(|attr| attribute_named(attr, "test") && matches!(attr.meta, syn::Meta::Path(_)))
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
        .filter(|attr| attribute_named(attr, "cfg"));
    let Some(condition) = conditions.next() else {
        return false;
    };
    conditions.next().is_none()
        && condition
            .parse_args_with(Punctuated::<syn::Ident, Token![,]>::parse_terminated)
            .is_ok_and(|names| names.len() == 1 && names[0].unraw() == "test")
}

fn matches_owner_name(name: &syn::Ident, expected: &str) -> bool {
    let name = name.to_string();
    let name = name.strip_prefix("r#").unwrap_or(&name);
    name.chars().next().is_some_and(char::is_uppercase)
        && !name.contains('_')
        && name.to_snake_case() == expected
}

fn type_name(item: &Item) -> Option<&syn::Ident> {
    match item {
        Item::Struct(item) => Some(&item.ident),
        Item::Enum(item) => Some(&item.ident),
        Item::Union(item) => Some(&item.ident),
        Item::Trait(item) => Some(&item.ident),
        Item::TraitAlias(item) => Some(&item.ident),
        Item::Type(item) => Some(&item.ident),
        _ => None,
    }
}
