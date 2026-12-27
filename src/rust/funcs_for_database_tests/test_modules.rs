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
#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
enum Evidence {
    Absent,
    Unverified,
    Direct,
}

// The same file can be reached through differently gated module routes.
#[derive(Eq, PartialEq, Ord, PartialOrd)]
struct Module {
    file: PathBuf,
    directory: PathBuf,
    wiring: Evidence,
}

impl Module {
    fn entry(root: &Path, target: &CargoTarget) -> Option<Self> {
        let path = target.src_path.strip_prefix(root).ok()?;
        // Required Cargo features are not guaranteed to be active in the caller’s build.
        let wiring = if target.required_features.is_empty() {
            // Default test discovery needs no feature selection.
            Evidence::Direct
        // A feature-gated route still exists but cannot prove coverage alone.
        } else {
            // Another unconditional route may later raise the evidence.
            Evidence::Unverified
        };
        Some(Self {
            file: path.to_owned(),
            directory: path.parent()?.to_owned(),
            wiring,
        })
    }
}

// boring:reason[69] Keep route evidence private so callers cannot treat a reachable but ignored file as passing.
#[derive(Default)]
pub(super) struct TestModules {
    files: BTreeMap<PathBuf, Evidence>,
}

// Cargo metadata lists custom test binaries but omits the harness setting.
// Only inspect manifests for packages that actually have a test pair to check.
// boring:reason[69] Cargo stores the test array under a named TOML key alongside unrelated package metadata.
#[derive(serde::Deserialize)]
struct Manifest {
    #[serde(default)]
    test: Vec<ManifestTest>,
}

// An omitted harness uses the built-in Rust test runner.
#[derive(serde::Deserialize)]
struct ManifestTest {
    name: String,
    harness: Option<bool>,
}

fn custom_harnesses(manifest: &Path) -> io::Result<BTreeSet<String>> {
    let source = std::fs::read_to_string(manifest)?;
    let parsed: Manifest = toml::from_str(&source)
        .map_err(|error| io::Error::other(format!("{}: {error}", manifest.display())))?;
    // boring:reason[24] Index explicit harness overrides once for membership checks across all Cargo targets.
    Ok(parsed
        .test
        .into_iter()
        .filter(|test| test.harness == Some(false))
        .map(|test| test.name)
        .collect())
}

const UNREACHABLE: &str = "No module path from an enabled Cargo integration test to";
const NO_TEST: &str = "No explicit, non-ignored test declaration in";
const EXTENSION: &str = "rs";
const MODULE_FILE: &str = "mod.rs";

impl TestModules {
    pub(super) fn collect(
        tree: &Worktree,
        // boring:reason[50] Option wraps a shared package borrow and remains Copy.
        package: Option<&CargoPackage>,
    ) -> io::Result<Self> {
        let mut modules = Self::default();
        // A synthetic workspace root provides no executable integration targets.
        let Some(package) = package else {
            // Preserve the distinction between an unreachable test and a metadata error.
            return Ok(modules);
        };
        let custom = custom_harnesses(&package.manifest_path)?;
        // boring:reason[24] Seed the traversal stack with enabled targets and extend it as external modules are discovered.
        let mut pending: Vec<_> = package
            .targets
            .iter()
            .filter(|target| target.test && target.kind.iter().any(|kind| kind == TEST_FLAG))
            .filter(|target| !custom.contains(&target.name))
            .filter_map(|target| Module::entry(&tree.root, target))
            .collect();
        scan(tree, &mut pending, &mut modules)?;
        Ok(modules)
        // boring:reason[51] Traversal drains pending targets and merges their evidence before returning the finished graph.
    }

    pub(super) fn problem(&self, path: &Path) -> Option<TestProblem> {
        // Reachability and active declarations are independent requirements.
        match self.files.get(path) {
            // Cargo never reached the file.
            None => Some(TestProblem::Required(UNREACHABLE)),
            // The file was visited but none of its declarations can run.
            Some(Evidence::Absent) => Some(TestProblem::Required(NO_TEST)),
            // Only unresolved wiring admits explicit confirmation.
            Some(Evidence::Unverified) => Some(TestProblem::UnverifiedWiring),
            // One unconditional route suffices.
            Some(Evidence::Direct) => None,
        }
    }
}

fn scan(tree: &Worktree, pending: &mut Vec<Module>, modules: &mut TestModules) -> io::Result<()> {
    // boring:reason[24] Keep one entry per distinct route so repeated imports are skipped without losing stronger evidence.
    let mut visited = BTreeSet::new();
    // New external modules join the same stack as Cargo entry points.
    while let Some(module) = pending.pop() {
        // Only files included in this snapshot can provide evidence.
        let path = &module.file;
        // boring:reason[25] Missing and previously visited routes require no file read.
        if !tree.sources.contains(path) || visited.contains(&module) {
            // A different wiring strength for this path is still eligible later.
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
    // boring:reason[51] A final module can rediscover the first route, so retain the set until the stack empties.
}

fn predicates<const TEST: bool>(
    // boring:reason[50] syn defines ParseStream as a borrowed ParseBuffer.
    input: ParseStream<'_>,
) -> syn::Result<Punctuated<Evidence, Token![,]>> {
    input.parse_terminated(predicate::<TEST>, Token![,])
}

const TEST_FLAG: &str = "test";
const ANY: &str = "any";
const ALL: &str = "all";
const NOT: &str = "not";
const CFG: &str = "cfg";
const CFG_ATTR: &str = "cfg_attr";
const IGNORE: &str = "ignore";
const PATH_OVERRIDE: &str = "path";
const TEST_NEUTRAL: &[&str] = &["allow", "warn", "deny", "forbid", "expect", "should_panic"];
const TEST_RUNTIMES: &[&str] = &["sqlx", "tokio", "async_std"];
const UNKNOWN_ATTRIBUTE: &str = "unsupported test attribute";
const EXPECT_LIST: &str = "expected configuration arguments";
const EXPECT_SINGLE: &str = "expected one configuration predicate";
const FIRST_ARGUMENT: usize = 0;
const ONE_ARGUMENT: usize = 1;
const TRUTH: [Evidence; 2] = [Evidence::Absent, Evidence::Direct];

// Evaluate the same syntax for both builds, leaving platform and feature choices unresolved.
fn predicate<const TEST: bool>(
    // boring:reason[50] syn parser callbacks receive a shared ParseBuffer through the ParseStream alias.
    input: ParseStream<'_>,
) -> syn::Result<Evidence> {
    use Evidence::{Absent, Direct, Unverified};
    // Boolean literals do not require project configuration.
    if input.peek(LitBool) {
        // Convert only an actual literal, never a feature named true or false.
        return Ok(TRUTH[usize::from(input.parse::<LitBool>()?.value)]);
    }
    let meta = input.parse::<Meta>()?;
    // The build mode fixes the test flag even when other predicates are unknown.
    if meta.path().is_ident(TEST_FLAG) && matches!(meta, Meta::Path(_)) {
        // Production and test targets can select opposite branches of the same declaration.
        return Ok(TRUTH[usize::from(TEST)]);
    }
    // All other bare flags and name-value options require external information.
    let Meta::List(list) = meta else {
        // Unknown flags cannot prove either presence or absence.
        return Ok(Unverified);
    };
    let args = list.parse_args_with(predicates::<TEST>)?;
    // Disjunction needs just one definitely enabled operand.
    if list.path.is_ident(ANY) {
        // An empty disjunction disables the item.
        return Ok(args.into_iter().max().unwrap_or(Absent));
    }
    // Conjunction needs every operand enabled.
    if list.path.is_ident(ALL) {
        // An empty conjunction places no restriction on the item.
        return Ok(args.into_iter().min().unwrap_or(Direct));
    }
    // Negation accepts exactly one operand and preserves uncertainty.
    if list.path.is_ident(NOT) && args.len() == ONE_ARGUMENT {
        // A missing platform fact cannot be inferred by negating it.
        return Ok(match args[FIRST_ARGUMENT] {
            // Negating a satisfied guard disables the declaration.
            Direct => Absent,
            // Negating a disabled guard enables the declaration.
            Absent => Direct,
            // Feature selection remains external to both builds.
            Unverified => Unverified,
        });
    }
    Ok(Unverified)
}

// A false guard applies no attributes. A possible guard can at most make availability uncertain.
fn conditional_attributes<const TEST: bool>(
    // boring:reason[50] syn parser callbacks receive a shared ParseBuffer through the ParseStream alias.
    input: ParseStream<'_>,
) -> syn::Result<Evidence> {
    use Evidence::{Absent, Direct, Unverified};
    let guard = predicate::<TEST>(input)?;
    input.parse::<Token![,]>()?;
    let attrs = input.parse_terminated(Meta::parse, Token![,])?;
    // Disabled attributes cannot affect module discovery or production membership.
    if guard == Absent {
        // Ignore even unknown macros under a provably false guard.
        return Ok(Direct);
    }
    let active = attrs.iter().try_fold(Direct, |current, attr| {
        // Nested configuration inherits the enclosing build mode.
        let name = attr.path().get_ident().map(|id| id.unraw().to_string());
        // Only configuration can prove that a declaration is excluded from production.
        if matches!(name.as_deref(), Some(CFG | CFG_ATTR)) {
            // Multiple enabled attributes combine conjunctively.
            return configuration::<TEST>(attr).map(|effect| current.min(effect));
        }
        // Lint levels do not change whether a test runs.
        if !TEST || name.as_deref().is_some_and(|n| TEST_NEUTRAL.contains(&n)) {
            // In production ignore controls the harness only.
            return Ok(current);
        }
        // An ignored test cannot establish coverage.
        if name.as_deref() == Some(IGNORE) {
            // Later attributes cannot re-enable an ignored declaration.
            return Ok(Absent);
        }
        Err(syn::Error::new_spanned(attr, UNKNOWN_ATTRIBUTE))
    })?;
    // When a guard is undecided the attribute might never be applied.
    if guard == Unverified {
        // Preserve direct evidence for attributes that have no effect either way.
        return Ok(active.max(Unverified));
    }
    Ok(active)
}

fn configuration<const TEST: bool>(attr: &Meta) -> syn::Result<Evidence> {
    // Both cfg forms require parenthesized arguments.
    let Meta::List(list) = attr else {
        // Reject a malformed declaration before looking for predicates.
        return Err(syn::Error::new_spanned(attr, EXPECT_LIST));
    };
    // Conditional attribute lists have a guard followed by one or more attributes or a trailing comma.
    if list
        .path
        .get_ident()
        .is_some_and(|name| name.unraw() == CFG_ATTR)
    {
        // Reuse the same build context for all nested guards.
        return list.parse_args_with(conditional_attributes::<TEST>);
    }
    let args = list.parse_args_with(predicates::<TEST>)?;
    // A trailing comma is valid but a second predicate requires all or any.
    if args.len() != ONE_ARGUMENT {
        // Invalid arity cannot supply reliable evidence.
        return Err(syn::Error::new_spanned(attr, EXPECT_SINGLE));
    }
    Ok(args[FIRST_ARGUMENT])
}

fn condition(attrs: &[Attribute]) -> Evidence {
    attrs
        .iter()
        .map(attribute_evidence)
        .min()
        .unwrap_or(Evidence::Direct)
}

fn attribute_evidence(attr: &Attribute) -> Evidence {
    // Namespaced test macros are classified separately by test_attribute.
    let Some(ident) = attr.path().get_ident() else {
        // A namespace alone supplies no guard.
        return Evidence::Direct;
    };
    // A disabled test or unsupported route cannot be used to confirm coverage.
    match ident.unraw().to_string().as_str() {
        // An override prevents discovery by conventional module paths.
        IGNORE | PATH_OVERRIDE => Evidence::Absent,
        // Malformed configuration cannot prove a test runs.
        CFG | CFG_ATTR => configuration::<true>(&attr.meta).unwrap_or(Evidence::Absent),
        // Ordinary metadata does not affect availability.
        _ => Evidence::Direct,
    }
}

// Retain possible production declarations when a feature or platform is unresolved.
pub(in crate::rust) fn production(attrs: &[Attribute]) -> bool {
    attrs
        .iter()
        .filter(|attr| {
            // Only these attributes can explicitly exclude a production item.
            attr.path()
                .get_ident()
                .is_some_and(|id| matches!(id.unraw().to_string().as_str(), CFG | CFG_ATTR))
        })
        .all(|attr| configuration::<false>(&attr.meta).ok() != Some(Evidence::Absent))
}

pub(in crate::rust) fn active(attrs: &[Attribute]) -> bool {
    condition(attrs) == Evidence::Direct
}

pub(in crate::rust) fn test_attribute(attr: &Attribute) -> bool {
    let mut path = attr.path().segments.iter();
    // A test needs either a bare marker or an explicitly supported runtime.
    let Some(first) = path.next() else {
        // Empty paths cannot identify a test.
        return false;
    };
    // The built-in test marker accepts no options.
    let Some(second) = path.next() else {
        // Reject malformed assignments and lists on the bare attribute.
        return first.ident.unraw() == TEST_FLAG && matches!(attr.meta, syn::Meta::Path(_));
    };
    second.ident.unraw() == TEST_FLAG
        && path.next().is_none()
        && TEST_RUNTIMES.contains(&first.ident.unraw().to_string().as_str())
        && !matches!(attr.meta, syn::Meta::NameValue(_))
    // boring:reason[51] The cursor must verify exhaustion after consuming the runtime and test marker.
}

// Only inline modules contribute tests to the current file. External modules have their own entry.
fn visit(
    items: &[Item],
    directory: &Path,
    // boring:reason[50] Evidence is a Copy enum holding the inherited route strength.
    wiring: Evidence,
    sources: &BTreeSet<PathBuf>,
    pending: &mut Vec<Module>,
) -> Evidence {
    // A disabled ancestor prevents every descendant from running.
    if wiring == Evidence::Absent {
        // Do not enqueue external files from a disabled route.
        return Evidence::Absent;
    }
    // Consume all items even after finding a test because siblings may enqueue more modules.
    items
        .iter()
        .filter_map(|item| {
            // A function contributes local evidence while a module can extend the worklist.
            match item {
                // Helpers without a test marker contribute no evidence.
                Item::Fn(function) => function
                    .attrs
                    .iter()
                    .any(test_attribute)
                    .then(|| wiring.min(condition(&function.attrs))),
                // Each child inherits the route to its parent.
                Item::Mod(module) => {
                    // Inline tests count here, while external tests are queued for their own file.
                    Some(visit_module(module, directory, wiring, sources, pending))
                }
                // Other items cannot independently establish a runnable test.
                _ => None,
            }
        })
        .max()
        .unwrap_or(Evidence::Absent)
}

fn visit_module(
    module: &syn::ItemMod,
    directory: &Path,
    // boring:reason[50] Evidence is a Copy enum holding the inherited route strength.
    wiring: Evidence,
    sources: &BTreeSet<PathBuf>,
    pending: &mut Vec<Module>,
) -> Evidence {
    let route = wiring.min(condition(&module.attrs));
    // A disabled module cannot contribute a test or any descendants.
    if route == Evidence::Absent {
        // Avoid probing a file that Cargo would not load.
        return Evidence::Absent;
    }
    let child = directory.join(module.ident.unraw().to_string());
    // boring:reason[26] syn pairs an inline module’s brace token with its items, which share the current file.
    if let Some((_, items)) = &module.content {
        // Inline declarations belong to this file but resolve child modules under the nested directory.
        return visit(items, &child, route, sources, pending);
    }
    // Use foo.rs with foo/. A sibling foo/mod.rs would make Rust's lookup ambiguous.
    let file = child.with_extension(EXTENSION);
    // Refuse to choose between two competing module locations.
    if sources.contains(&file) && !sources.contains(&child.join(MODULE_FILE)) {
        // External tests count for their own file only.
        pending.push(Module {
            file,
            directory: child,
            wiring: route,
        });
    }
    Evidence::Absent
}

#[cfg(test)]
mod tests_for_active;

#[cfg(test)]
mod tests_for_attribute_evidence;

#[cfg(test)]
mod tests_for_condition;

#[cfg(test)]
mod tests_for_conditional_attributes;

#[cfg(test)]
mod tests_for_configuration;

#[cfg(test)]
mod tests_for_predicate;

#[cfg(test)]
mod tests_for_predicates;

#[cfg(test)]
mod tests_for_production;

#[cfg(test)]
mod tests_for_test_attribute;

#[cfg(test)]
mod tests_for_entry;

#[cfg(test)]
mod tests_for_custom_harnesses;

#[cfg(test)]
mod tests_for_collect;

#[cfg(test)]
mod tests_for_problem;

#[cfg(test)]
mod tests_for_scan;

#[cfg(test)]
mod tests_for_visit;

#[cfg(test)]
mod tests_for_visit_module;
