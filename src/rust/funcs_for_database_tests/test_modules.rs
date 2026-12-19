//! Follow test declarations from enabled Cargo integration targets.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use syn::{Attribute, Item, Meta, Token, ext::IdentExt, punctuated::Punctuated};

use super::TestProblem;
use crate::git_worktree::Worktree;

// A chain is only as certain as its weakest link. A direct route wins over a conditional one.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
enum Evidence {
    Absent,
    Unverified,
    Direct,
}

#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct Module {
    file: PathBuf,
    directory: PathBuf,
    wiring: Evidence,
}

#[derive(Default)]
pub(super) struct TestModules {
    files: BTreeMap<PathBuf, Evidence>,
}

impl TestModules {
    pub(super) fn collect(tree: &Worktree, entries: &[PathBuf]) -> io::Result<Self> {
        let mut modules = Self::default();
        let mut pending: Vec<_> = entries
            .iter()
            .map(|path| Module {
                file: path.clone(),
                directory: path.parent().unwrap().to_owned(),
                wiring: Evidence::Direct,
            })
            .collect();
        scan(tree, &mut pending, &mut modules)?;
        Ok(modules)
    }

    pub(super) fn problem(&self, path: &Path) -> Option<TestProblem> {
        match self.files.get(path) {
            None => Some(TestProblem::Required(
                "No module path from an enabled Cargo integration test to",
            )),
            Some(Evidence::Absent) => Some(TestProblem::Required(
                "No explicit, non-ignored test declaration in",
            )),
            Some(Evidence::Unverified) => Some(TestProblem::UnverifiedWiring),
            Some(Evidence::Direct) => None,
        }
    }
}

fn scan(tree: &Worktree, pending: &mut Vec<Module>, modules: &mut TestModules) -> io::Result<()> {
    let mut visited = BTreeSet::new();
    while let Some(module) = pending.pop() {
        let path = &module.file;
        if !tree.sources.contains(path) || visited.contains(&module) {
            continue;
        }
        let source = std::fs::read_to_string(tree.root.join(path))?;
        let syntax = syn::parse_file(&source)
            .map_err(|e| io::Error::other(format!("{}: {e}", path.display())))?;
        let wiring = module.wiring.min(condition(&syntax.attrs));
        let tested = visit(
            &syntax.items,
            &module.directory,
            wiring,
            &tree.sources,
            pending,
        );
        modules
            .files
            .entry(path.clone())
            .and_modify(|value| *value = tested.max(*value))
            .or_insert(tested);
        visited.insert(module);
    }
    Ok(())
}

// Evaluate only facts known for a test build. Feature and platform choices belong to the project.
fn predicate(meta: &Meta) -> Evidence {
    use Evidence::{Absent, Direct, Unverified};
    if meta.path().is_ident("test") {
        return Direct;
    }
    let Meta::List(list) = meta else {
        return Unverified;
    };
    let Ok(args) = list.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated) else {
        return Absent;
    };
    if list.path.is_ident("any") {
        args.iter().map(predicate).max().unwrap_or(Absent)
    } else if list.path.is_ident("all") {
        args.iter().map(predicate).min().unwrap_or(Direct)
    } else if list.path.is_ident("not") && args.len() == 1 {
        match predicate(&args[0]) {
            Direct => Absent,
            Absent => Direct,
            Unverified => Unverified,
        }
    } else {
        Unverified
    }
}

fn condition(attrs: &[Attribute]) -> Evidence {
    attrs
        .iter()
        .map(attribute_evidence)
        .min()
        .unwrap_or(Evidence::Direct)
}

fn attribute_evidence(attr: &Attribute) -> Evidence {
    let Some(ident) = attr.path().get_ident() else {
        return Evidence::Direct;
    };
    let name = ident.unraw();
    if name == "ignore" || name == "cfg_attr" || name == "path" {
        return Evidence::Absent;
    }
    if name != "cfg" {
        return Evidence::Direct;
    }
    match attr.parse_args_with(Punctuated::<Meta, Token![,]>::parse_terminated) {
        Ok(args) if args.len() == 1 => predicate(&args[0]),
        _ => Evidence::Absent,
    }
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

// Only inline modules contribute tests to the current file. External modules have their own entry.
fn visit(
    items: &[Item],
    directory: &Path,
    wiring: Evidence,
    sources: &BTreeSet<PathBuf>,
    pending: &mut Vec<Module>,
) -> Evidence {
    let mut tested = Evidence::Absent;
    if wiring == Evidence::Absent {
        return tested;
    }
    for item in items {
        match item {
            Item::Fn(function) if function.attrs.iter().any(test_attribute) => {
                tested = tested.max(wiring.min(condition(&function.attrs)));
            }
            Item::Mod(module) => {
                tested = tested.max(visit_module(module, directory, wiring, sources, pending));
            }
            _ => {}
        }
    }
    tested
}

fn visit_module(
    module: &syn::ItemMod,
    directory: &Path,
    wiring: Evidence,
    sources: &BTreeSet<PathBuf>,
    pending: &mut Vec<Module>,
) -> Evidence {
    let route = wiring.min(condition(&module.attrs));
    if route == Evidence::Absent {
        return Evidence::Absent;
    }
    let child = directory.join(module.ident.unraw().to_string());
    if let Some((_, items)) = &module.content {
        return visit(items, &child, route, sources, pending);
    }
    // Use foo.rs with foo/. A sibling foo/mod.rs would make Rust's lookup ambiguous.
    let file = child.with_extension("rs");
    if sources.contains(&file) && !sources.contains(&child.join("mod.rs")) {
        pending.push(Module {
            file,
            directory: child,
            wiring: route,
        });
    }
    Evidence::Absent
}
