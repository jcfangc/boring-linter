use std::io;
use std::path::Path;

use heck::ToSnakeCase;
use syn::Item;
use syn::ext::IdentExt;

use crate::git_worktree::is_worktree_file;
use crate::{Diagnostic, Severity};

pub fn is_type_owner(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "rs")
        && path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| stem.starts_with("type_"))
}

pub fn check_type_layout<'a>(
    root: &Path,
    path: &'a Path,
    source: &str,
) -> io::Result<Vec<Diagnostic<'a>>> {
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
    check_owner_modules(root, path, &file, &mut findings)?;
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

fn check_owner_modules<'a>(
    root: &Path,
    owner: &'a Path,
    file: &syn::File,
    findings: &mut Vec<Diagnostic<'a>>,
) -> io::Result<()> {
    for item in &file.items {
        let Item::Mod(module) = item else { continue };
        let name = module.ident.unraw().to_string();
        let Some(kind) = owner_module_kind(module, &name) else {
            continue;
        };
        let expected = owner.with_extension("").join(format!("{name}.rs"));
        if module.content.is_none() && is_worktree_file(root, &expected)? {
            continue;
        }
        findings.push(Diagnostic {
            rule: kind.rule(),
            path: owner,
            line: module.ident.span().start().line,
            severity: Severity::Error,
            cause: format!(
                "The {} module requires a separate file at {expected:?}.",
                kind.description()
            ),
            remedy: "Declare the module with mod name; and place it in the shown file.",
            exemption_reason: None,
        });
    }
    Ok(())
}

enum OwnerModuleKind {
    Test,
    Implementation,
}

impl OwnerModuleKind {
    fn rule(&self) -> &'static str {
        match self {
            Self::Test => "RUST_TEST_MODULE",
            Self::Implementation => "RUST_IMPL_MODULE",
        }
    }

    fn description(&self) -> &'static str {
        match self {
            Self::Test => "test",
            Self::Implementation => "implementation",
        }
    }
}

fn owner_module_kind(module: &syn::ItemMod, name: &str) -> Option<OwnerModuleKind> {
    if module
        .attrs
        .iter()
        .any(|attr| attr.path().is_ident("path") || attr.path().is_ident("cfg_attr"))
    {
        return None;
    }
    if name.starts_with("tests_for_") && has_simple_test_cfg(module) {
        return Some(OwnerModuleKind::Test);
    }
    if name.starts_with("impls_for_")
        && !module.attrs.iter().any(|attr| attr.path().is_ident("cfg"))
    {
        return Some(OwnerModuleKind::Implementation);
    }
    None
}

fn has_simple_test_cfg(module: &syn::ItemMod) -> bool {
    let mut conditions = module
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("cfg"));
    matches!(conditions.next(), Some(attr) if attr.parse_args::<syn::Ident>().is_ok_and(|name| name == "test"))
        && conditions.next().is_none()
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
