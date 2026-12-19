//! Follow conventional Rust module declarations from enabled Cargo integration targets.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use syn::{Attribute, Item, Token, ext::IdentExt, punctuated::Punctuated};

use crate::git_worktree::Worktree;

// A file's own test declaration must be reachable. Tests in other files cannot stand in for it.
#[derive(Default)]
pub(super) struct TestModules {
    files: BTreeMap<PathBuf, bool>,
}

impl TestModules {
    pub(super) fn collect(tree: &Worktree, entries: &[PathBuf]) -> io::Result<Self> {
        let mut modules = Self::default();
        let mut pending: Vec<_> = entries
            .iter()
            .map(|path| (path.clone(), path.parent().unwrap().to_owned()))
            .collect();
        while let Some((path, directory)) = pending.pop() {
            if !tree.sources.contains(&path) || modules.files.contains_key(&path) {
                continue;
            }
            let source = std::fs::read_to_string(tree.root.join(&path))?;
            let syntax = syn::parse_file(&source)
                .map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;
            let tested = enabled(&syntax.attrs)
                && visit(&syntax.items, &directory, &tree.sources, &mut pending);
            modules.files.insert(path, tested);
        }
        Ok(modules)
    }

    pub(super) fn problem(&self, path: &Path) -> Option<&'static str> {
        match self.files.get(path) {
            None => Some("Cannot verify a module path from an enabled Cargo integration test to"),
            Some(false) => Some("No explicit, non-ignored test declaration in"),
            Some(true) => None,
        }
    }
}

// Arbitrary feature predicates, attribute expansion and path overrides need project-specific evidence.
fn enabled(attrs: &[Attribute]) -> bool {
    attrs.iter().all(|attr| {
        let Some(ident) = attr.path().get_ident() else {
            return true;
        };
        let name = ident.unraw();
        if name == "cfg" {
            return attr
                .parse_args_with(Punctuated::<syn::Ident, Token![,]>::parse_terminated)
                .is_ok_and(|names| names.len() == 1 && names[0].unraw() == "test");
        }
        name != "ignore" && name != "path" && name != "cfg_attr"
    })
}

fn test_attribute(attr: &Attribute) -> bool {
    let mut path = attr.path().segments.iter();
    let Some(first) = path.next() else {
        return false;
    };
    let Some(second) = path.next() else {
        return first.ident.unraw() == "test" && matches!(attr.meta, syn::Meta::Path(_));
    };
    second.ident.unraw() == "test"
        && path.next().is_none()
        && matches!(
            first.ident.unraw().to_string().as_str(),
            "sqlx" | "tokio" | "async_std"
        )
        && !matches!(attr.meta, syn::Meta::NameValue(_))
}

fn visit(
    items: &[Item],
    directory: &Path,
    sources: &BTreeSet<PathBuf>,
    pending: &mut Vec<(PathBuf, PathBuf)>,
) -> bool {
    let mut tested = false;
    for item in items {
        match item {
            Item::Fn(function) if enabled(&function.attrs) => {
                tested |= function.attrs.iter().any(test_attribute);
            }
            Item::Mod(module) if enabled(&module.attrs) => {
                let child = directory.join(module.ident.unraw().to_string());
                if let Some((_, items)) = &module.content {
                    tested |= visit(items, &child, sources, pending);
                    continue;
                }
                // Rust rejects ambiguous siblings foo.rs and foo/mod.rs.
                let flat = child.with_extension("rs");
                let nested = child.join("mod.rs");
                match (sources.contains(&flat), sources.contains(&nested)) {
                    (true, false) => pending.push((flat, child)),
                    (false, true) => pending.push((nested, child)),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    tested
}
