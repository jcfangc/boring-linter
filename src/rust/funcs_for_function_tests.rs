//! theme: function_tests
//! Match each implemented Rust function to a dedicated child test module.
pub(super) mod declarations;
mod properties;

use super::OwnerModuleFinding;
use super::funcs_for_cargo_metadata::{CargoTarget, workspace_packages};
use super::funcs_for_database_tests::test_modules::{active, production, test_attribute};
use crate::{general::LineReasons, git_worktree::Worktree};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use syn::{Item, ext::IdentExt};

const UNIT: u16 = 94;
const PROPERTY: u16 = 95;

const MANIFEST: &str = "Cargo.toml";
const BIN: &str = "bin";
const LIB: &str = "lib";
const NAME: &str = "name";
const HARNESS: &str = "harness";
const TARGETS: &[&str] = &[
    LIB,
    "rlib",
    "cdylib",
    "dylib",
    "staticlib",
    "proc-macro",
    BIN,
];
const ROOT: &str = "";
const TESTS: &str = "tests_for_";
const SUPPORT: &str = "test_support_for_";
const OVERRIDE: &str = "path";
const RUST: &str = "rs";
const MODULE: &str = "mod.rs";

// Each obligation has its own diagnostic and its own evidence bit.
struct Obligation {
    number: u16,
    code: &'static str,
    kind: &'static str,
    present: bool,
}

// Ordinary test declarations and property macros are independent.
#[derive(Clone, Copy, Default)]
struct Evidence {
    unit: bool,
    property: bool,
}

// A target borrows its repository-relative path until the visited index takes ownership.
struct TargetRoot<'a> {
    path: &'a Path,
    wired: bool,
}

// The same source may appear in targets with different harness settings.
#[derive(Ord, PartialOrd, Eq, PartialEq)]
struct Route {
    path: PathBuf,
    wired: bool,
}

// One review owns the snapshot and all findings across workspace members.
struct Review<'a> {
    tree: &'a Worktree,
    rules: &'a [u16],
    findings: Vec<OwnerModuleFinding>,
    seen: BTreeSet<Route>,
}

// Inline modules inherit the source but use a separate child directory.
#[derive(Clone, Copy)]
struct Scope<'a> {
    path: &'a Path,
    dir: &'a Path,
    reasons: &'a LineReasons,
    wired: bool,
}

fn harness(manifest: &toml::Value, target: &CargoTarget) -> bool {
    // Cargo metadata reports test=false directly but omits harness=false.
    let spec = if target.kind.iter().any(|kind| kind == BIN) {
        // A binary can override its own test harness independently.
        manifest
            .get(BIN)
            .and_then(|v| v.as_array())
            .and_then(|bins| {
                // Match the resolved target even when it is not the package default.
                bins.iter()
                    .find(|bin| bin.get(NAME).and_then(|v| v.as_str()) == Some(&target.name))
            })
    } else {
        // A library target has at most one explicit harness declaration.
        manifest.get(LIB)
    };
    target.test
        && target.required_features.is_empty()
        && spec.and_then(|v| v.get(HARNESS)).and_then(|v| v.as_bool()) != Some(false)
}

pub fn check_function_tests(tree: &Worktree, rules: &[u16]) -> io::Result<Vec<OwnerModuleFinding>> {
    let mut review = Review {
        tree,
        rules,
        // boring:reason[24] Sort and deduplicate findings across targets before returning the diagnostic list.
        findings: Vec::new(),
        // boring:reason[24] Index each file at most once per harness state across the workspace.
        seen: BTreeSet::new(),
    };
    let manifest = tree.root.join(MANIFEST);
    // Integration tests, examples and build scripts have no production target here.
    for package in workspace_packages(&manifest)? {
        // Read harness settings from the manifest that owns these targets.
        let doc: toml::Value = toml::from_str(&std::fs::read_to_string(&package.manifest_path)?)
            .map_err(io::Error::other)?;
        review.package(&doc, &package.targets)?;
    }
    review.findings.sort_by(|a, b| {
        // Keep diagnostic ordering independent of Cargo traversal order.
        a.path
            .cmp(&b.path)
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.rule.cmp(b.rule))
            .then_with(|| a.cause.cmp(&b.cause))
    });
    review.findings.dedup_by(|a, b| {
        // Keep distinct obligations at the same source location.
        a.rule == b.rule && a.line == b.line && a.path == b.path && a.cause == b.cause
    });
    Ok(review.findings)
    // boring:reason[51] All package visits must finish before sorting and deduplicating the shared result.
}

impl Review<'_> {
    fn package(&mut self, doc: &toml::Value, targets: &[CargoTarget]) -> io::Result<()> {
        let tree = self.tree;
        let production_targets = targets.iter().filter(|target| {
            // Examples and test binaries do not own production declarations.
            target
                .kind
                .iter()
                .any(|kind| TARGETS.contains(&kind.as_str()))
        });
        let local = production_targets.filter_map(|target| {
            // Cargo may resolve a target outside the selected repository.
            let path = target.src_path.strip_prefix(&tree.root).ok()?;
            Some(TargetRoot {
                path,
                wired: harness(doc, target),
            })
        });
        // A disabled harness still leaves the production functions in scope.
        for route in local {
            // Use the target directory for the first level of module lookup.
            let path = route.path;
            self.file(path, path.parent().unwrap_or(Path::new(ROOT)), route.wired)?;
        }
        Ok(())
    }

    fn file(&mut self, path: &Path, dir: &Path, wired: bool) -> io::Result<()> {
        let tree = self.tree;
        // The Git snapshot bounds both production and test module lookups.
        if !tree.sources.contains(path)
            || !self.seen.insert(Route {
                path: path.to_owned(),
                wired,
            })
        {
            // Never read excluded files or revisit an identical route.
            return Ok(());
        }
        let source = std::fs::read_to_string(tree.root.join(path))?;
        let file = parse(path, &source)?;
        // File-level cfg(test) applies to all helpers in the file.
        if production(&file.attrs) {
            // boring:reason[26] The comment scanner supplies line and text, while LineReasons reads the snapshot directly.
            let comments = super::line_comments(&source).map(|(line, _)| line);
            let reasons = LineReasons::new(&source, comments);
            self.module(
                &file.items,
                &Scope {
                    path,
                    dir,
                    reasons: &reasons,
                    wired: wired && active(&file.attrs),
                },
            )?;
        }
        Ok(())
    }

    fn module(&mut self, items: &[Item], scope: &Scope<'_>) -> io::Result<()> {
        // boring:reason[24] Index sibling test modules by name before matching declarations in either source order.
        let mut tests = BTreeMap::new();
        let children = items.iter().filter_map(|item| {
            // Only module declarations introduce sibling namespaces.
            match item {
                // A module can contain tests or production declarations.
                Item::Mod(module) => Some(module),
                // Functions are matched after all siblings have been indexed.
                _ => None,
            }
        });
        // Unreferenced files beside a function cannot claim it.
        for module in children {
            // Index this child before matching declarations in its parent.
            self.child(module, scope, &mut tests)?;
        }
        // One test module cannot discharge obligations for two distinct definitions.
        for function in declarations::functions(items) {
            // An undeclared file cannot satisfy either obligation.
            let evidence = tests.get(&function.module).copied().unwrap_or_default();
            self.review(scope, &function, &evidence);
        }
        Ok(())
        // boring:reason[51] The last sibling can still invalidate an earlier claim before lookup.
    }

    fn child(
        &mut self,
        module: &syn::ItemMod,
        scope: &Scope<'_>,
        tests: &mut BTreeMap<String, Evidence>,
    ) -> io::Result<()> {
        let name = module.ident.unraw().to_string();
        let child = scope.dir.join(&name);
        let wired = scope.wired && active(&module.attrs);
        // Test modules provide evidence and do not recursively incur test obligations.
        if name.starts_with(TESTS) {
            // Multiple declarations of this name cannot prove unique ownership.
            let evidence = self.evidence(module, &child, wired)?;
            tests
                .entry(name)
                .and_modify(|v| *v = Evidence::default())
                .or_insert(evidence);
            return Ok(());
        }
        // Exclude test helpers and nonstandard paths whose ownership cannot be resolved.
        if name.starts_with(SUPPORT)
            || !production(&module.attrs)
            || module.attrs.iter().any(|a| a.path().is_ident(OVERRIDE))
        {
            // A helper or overridden module has no conventional production route here.
            return Ok(());
        }
        // boring:reason[26] syn stores the inline body alongside its braces, while external modules have no body.
        if let Some((_, nested)) = &module.content {
            // Keep the parent file and its comment positions for inline declarations.
            self.module(
                nested,
                &Scope {
                    dir: &child,
                    wired,
                    ..*scope
                },
            )?;
        } else if let Some(path) = self.child_file(&child) {
            // Resolve out-of-line declarations from this module only.
            self.file(&path, &child, wired)?;
        }
        Ok(())
    }

    fn child_file(&self, child: &Path) -> Option<PathBuf> {
        let tree = self.tree;
        let mut options = [child.with_extension(RUST), child.join(MODULE)]
            .into_iter()
            .filter(|p| tree.sources.contains(p));
        let path = options.next()?;
        options.next().is_none().then_some(path)
        // boring:reason[51] The second probe must consume the same iterator to reject competing layouts.
    }

    fn evidence(&self, module: &syn::ItemMod, child: &Path, wired: bool) -> io::Result<Evidence> {
        // A conditional or disabled test module does not establish an active test.
        if !wired {
            // Avoid reading test files when their enclosing target cannot execute them.
            return Ok(Evidence::default());
        }
        // boring:reason[26] syn pairs the brace token with the declarations of an inline test module.
        if let Some((_, items)) = &module.content {
            // Inline tests inherit the module’s already verified route.
            return Ok(self.tests(items));
        }
        // Both missing and ambiguous module paths leave the obligation open.
        let Some(path) = self.child_file(child) else {
            // Leave both test obligations open without a verified declaration.
            return Ok(Evidence::default());
        };
        let tree = self.tree;
        let file = parse(&path, &std::fs::read_to_string(tree.root.join(&path))?)?;
        // Inner attributes can disable an otherwise connected file.
        if !active(&file.attrs) {
            // The file’s own guard takes precedence over the parent module declaration.
            return Ok(Evidence::default());
        }
        Ok(self.tests(&file.items))
    }

    fn tests(&self, items: &[Item]) -> Evidence {
        // Macro-generated tests cannot simultaneously discharge the unit obligation.
        let unit = items.iter().any(|item| {
            // Check visibility on the declaration itself in addition to its enclosing module.
            matches!(item, Item::Fn(f) if active(&f.attrs) && f.attrs.iter().any(test_attribute))
        });
        let property = self.rules.contains(&PROPERTY)
            && items
                .iter()
                .any(|item| matches!(item,Item::Macro(m) if properties::property_test(m)));
        Evidence { unit, property }
    }

    fn review(&mut self, scope: &Scope<'_>, f: &declarations::Function, evidence: &Evidence) {
        const UNIT_CODE: &str = "RUST_FUNCTION_UNIT_TEST";
        const PROPERTY_CODE: &str = "RUST_FUNCTION_PROPERTY_TEST";
        const UNIT_KIND: &str = "unit";
        const PROPERTY_KIND: &str = "property";
        let obligations = [
            Obligation {
                number: UNIT,
                code: UNIT_CODE,
                kind: UNIT_KIND,
                present: evidence.unit,
            },
            Obligation {
                number: PROPERTY,
                code: PROPERTY_CODE,
                kind: PROPERTY_KIND,
                present: evidence.property,
            },
        ];
        let rules = self.rules;
        let missing = obligations.into_iter().filter(|check| {
            // Each obligation needs its own explanation or an active, unambiguous declaration.
            let number = check.number;
            let covered = f.unique && f.wired && check.present;
            let explained =
                scope.reasons.contains(f.first, number) || scope.reasons.contains(f.line, number);
            rules.contains(&number) && !covered && !explained
        });
        // Report each missing kind independently at the production definition.
        for Obligation { code, kind, .. } in missing {
            // Keep the expected module in the diagnostic even when it is ambiguous.
            self.findings.push(OwnerModuleFinding {
                rule: code,
                path: scope.path.to_owned(),
                line: f.line,
                cause: format!(
                    "Cannot verify a dedicated active {kind} test for {} in {}.",
                    f.name, f.module
                ),
            });
        }
    }
}

fn parse(path: &Path, source: &str) -> io::Result<syn::File> {
    syn::parse_file(source).map_err(|e| io::Error::other(format!("{}: {e}", path.display())))
}

#[cfg(test)]
mod test_support_for_review;

#[cfg(test)]
mod tests_for_check_function_tests;

#[cfg(test)]
mod tests_for_child;

#[cfg(test)]
mod tests_for_child_file;

#[cfg(test)]
mod tests_for_evidence;

#[cfg(test)]
mod tests_for_file;

#[cfg(test)]
mod tests_for_harness;

#[cfg(test)]
mod tests_for_module;

#[cfg(test)]
mod tests_for_package;

#[cfg(test)]
mod tests_for_parse;

#[cfg(test)]
mod tests_for_review;

#[cfg(test)]
mod tests_for_tests;
