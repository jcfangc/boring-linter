//! Follow test declarations from enabled Cargo integration targets.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Item, LitBool, Meta, Token, ext::IdentExt, punctuated::Punctuated};

use super::{CargoPackage, TestProblem};
use crate::git_worktree::Worktree;
use crate::rust::funcs_for_cargo_metadata::CargoTarget;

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

impl Module {
    fn entry(root: &Path, target: &CargoTarget) -> Option<Self> {
        let path = target.src_path.strip_prefix(root).ok()?;
        let wiring = if target.required_features.is_empty() {
            Evidence::Direct
        } else {
            Evidence::Unverified
        };
        Some(Self {
            file: path.to_owned(),
            directory: path.parent()?.to_owned(),
            wiring,
        })
    }
}

#[derive(Default)]
pub(super) struct TestModules {
    files: BTreeMap<PathBuf, Evidence>,
}

// Cargo metadata lists custom test binaries but omits the harness setting.
// Only inspect manifests for packages that actually have a test pair to check.
#[derive(serde::Deserialize)]
struct Manifest {
    #[serde(default)]
    test: Vec<ManifestTest>,
}

#[derive(serde::Deserialize)]
struct ManifestTest {
    name: String,
    harness: Option<bool>,
}

fn custom_harnesses(manifest: &Path) -> io::Result<BTreeSet<String>> {
    let source = std::fs::read_to_string(manifest)?;
    let parsed: Manifest = toml::from_str(&source)
        .map_err(|error| io::Error::other(format!("{}: {error}", manifest.display())))?;
    Ok(parsed
        .test
        .into_iter()
        .filter(|test| test.harness == Some(false))
        .map(|test| test.name)
        .collect())
}

impl TestModules {
    pub(super) fn collect(tree: &Worktree, package: Option<&CargoPackage>) -> io::Result<Self> {
        let mut modules = Self::default();
        let Some(package) = package else {
            return Ok(modules);
        };
        let custom = custom_harnesses(&package.manifest_path)?;
        let mut pending: Vec<_> = package
            .targets
            .iter()
            .filter(|target| target.test && target.kind.iter().any(|kind| kind == "test"))
            .filter(|target| !custom.contains(&target.name))
            .filter_map(|target| Module::entry(&tree.root, target))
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

fn predicates<const TEST: bool>(
    input: ParseStream<'_>,
) -> syn::Result<Punctuated<Evidence, Token![,]>> {
    input.parse_terminated(predicate::<TEST>, Token![,])
}

// Evaluate only facts known for a test build. Feature and platform choices belong to the project.
fn predicate<const TEST: bool>(input: ParseStream<'_>) -> syn::Result<Evidence> {
    use Evidence::{Absent, Direct, Unverified};
    if input.peek(LitBool) {
        return Ok(if input.parse::<LitBool>()?.value {
            Direct
        } else {
            Absent
        });
    }
    let meta = input.parse::<Meta>()?;
    if matches!(&meta, Meta::Path(path) if path.is_ident("test")) {
        return Ok(if TEST { Direct } else { Absent });
    }
    let Meta::List(list) = meta else {
        return Ok(Unverified);
    };
    let args = list.parse_args_with(predicates::<TEST>)?;
    Ok(if list.path.is_ident("any") {
        args.into_iter().max().unwrap_or(Absent)
    } else if list.path.is_ident("all") {
        args.into_iter().min().unwrap_or(Direct)
    } else if list.path.is_ident("not") && args.len() == 1 {
        match args[0] {
            Direct => Absent,
            Absent => Direct,
            Unverified => Unverified,
        }
    } else {
        Unverified
    })
}

// A test is present if the guard is false or the enabled attributes allow it.
// Unknown attribute macros and path overrides still cannot prove the module chain.
fn conditional_attributes(input: ParseStream<'_>) -> syn::Result<Evidence> {
    use Evidence::{Absent, Direct, Unverified};
    let guard = predicate::<true>(input)?;
    input.parse::<Token![,]>()?;
    let attrs = input.parse_terminated(Meta::parse, Token![,])?;
    if guard == Absent {
        return Ok(Direct);
    }
    let mut active = Direct;
    for attr in attrs {
        let Some(name) = attr.path().get_ident() else {
            return Err(syn::Error::new_spanned(attr, "unsupported test attribute"));
        };
        let action = match name.unraw().to_string().as_str() {
            "allow" | "warn" | "deny" | "forbid" | "expect" | "should_panic" => Direct,
            "ignore" => Absent,
            "cfg" | "cfg_attr" => configuration(&attr)?,
            _ => return Err(syn::Error::new_spanned(attr, "unsupported test attribute")),
        };
        active = active.min(action);
    }
    Ok(if guard == Unverified {
        active.max(Unverified)
    } else {
        active
    })
}

fn configuration(attr: &Meta) -> syn::Result<Evidence> {
    let Meta::List(list) = attr else {
        return Err(syn::Error::new_spanned(
            attr,
            "expected configuration arguments",
        ));
    };
    if list
        .path
        .get_ident()
        .is_some_and(|name| name.unraw() == "cfg_attr")
    {
        return list.parse_args_with(conditional_attributes);
    }
    let args = list.parse_args_with(predicates::<true>)?;
    if args.len() != 1 {
        return Err(syn::Error::new_spanned(
            attr,
            "expected one configuration predicate",
        ));
    }
    Ok(args[0])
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
    match ident.unraw().to_string().as_str() {
        "ignore" | "path" => Evidence::Absent,
        "cfg" | "cfg_attr" => configuration(&attr.meta).unwrap_or(Evidence::Absent),
        _ => Evidence::Direct,
    }
}

// A production declaration may be conditional, but never require tests for cfg(test) helpers.
pub(in crate::rust) fn production(attrs: &[Attribute]) -> bool {
    attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .all(|a| a.parse_args_with(predicate::<false>).ok() != Some(Evidence::Absent))
}

pub(in crate::rust) fn active(attrs: &[Attribute]) -> bool {
    condition(attrs) == Evidence::Direct
}

pub(in crate::rust) fn test_attribute(attr: &Attribute) -> bool {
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
