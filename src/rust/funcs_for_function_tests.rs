//! Match each implemented Rust function to a dedicated child test module.
pub(super) mod declarations;
mod properties;

use super::OwnerModuleFinding;
use super::funcs_for_cargo_metadata::{CargoTarget, workspace_packages};
use super::funcs_for_database_tests::test_modules::{active, production, test_attribute};
use crate::{general::LineReasons, git_worktree::Worktree};
use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use syn::{Item, ext::IdentExt};

const UNIT: u16 = 94;
const PROPERTY: u16 = 95;

#[derive(Clone, Copy, Default)]
struct Evidence {
    unit: bool,
    property: bool,
}

struct Review<'a> {
    tree: &'a Worktree,
    rules: &'a [u16],
    findings: Vec<OwnerModuleFinding>,
    seen: BTreeSet<(PathBuf, bool)>,
}

struct Scope<'a> {
    path: &'a Path,
    dir: &'a Path,
    reasons: &'a LineReasons,
    wired: bool,
}

fn harness(manifest: &toml::Value, target: &CargoTarget) -> bool {
    // Cargo metadata reports test=false directly but omits harness=false.
    let spec = if target.kind.iter().any(|kind| kind == "bin") {
        manifest
            .get("bin")
            .and_then(|v| v.as_array())
            .and_then(|bins| {
                bins.iter()
                    .find(|bin| bin.get("name").and_then(|v| v.as_str()) == Some(&target.name))
            })
    } else {
        // A library target has at most one explicit harness declaration.
        manifest.get("lib")
    };
    target.test
        && target.required_features.is_empty()
        && spec
            .and_then(|v| v.get("harness"))
            .and_then(|v| v.as_bool())
            != Some(false)
}

pub fn check_function_tests(tree: &Worktree, rules: &[u16]) -> io::Result<Vec<OwnerModuleFinding>> {
    let mut review = Review {
        tree,
        rules,
        findings: Vec::new(),
        seen: BTreeSet::new(),
    };
    let manifest = tree.root.join("Cargo.toml");
    // Integration tests, examples and build scripts have no production target here.
    for package in workspace_packages(&manifest)? {
        let doc: toml::Value = toml::from_str(&std::fs::read_to_string(&package.manifest_path)?)
            .map_err(io::Error::other)?;
        review.package(&doc, package.targets)?;
    }
    review.findings.sort_by(|a, b| {
        (&a.path, a.line, a.rule, &a.cause).cmp(&(&b.path, b.line, b.rule, &b.cause))
    });
    review.findings.dedup_by(|a, b| {
        a.rule == b.rule && a.line == b.line && a.path == b.path && a.cause == b.cause
    });
    Ok(review.findings)
}

impl Review<'_> {
    fn package(&mut self, doc: &toml::Value, targets: Vec<CargoTarget>) -> io::Result<()> {
        // A disabled harness still leaves the production functions in scope.
        for target in targets {
            // Only library and executable roots introduce application code.
            if !target.kind.iter().any(|kind| {
                matches!(
                    kind.as_str(),
                    "lib" | "rlib" | "cdylib" | "dylib" | "staticlib" | "proc-macro" | "bin"
                )
            }) {
                continue;
            }
            // Never follow target paths outside the selected repository.
            let Ok(path) = target.src_path.strip_prefix(&self.tree.root) else {
                continue;
            };
            self.file(
                path,
                path.parent().unwrap_or(Path::new("")),
                harness(doc, &target),
            )?;
        }
        Ok(())
    }

    fn file(&mut self, path: &Path, dir: &Path, wired: bool) -> io::Result<()> {
        // The Git snapshot bounds both production and test module lookups.
        if !self.tree.sources.contains(path) || !self.seen.insert((path.to_owned(), wired)) {
            return Ok(());
        }
        let source = std::fs::read_to_string(self.tree.root.join(path))?;
        let file = parse(path, &source)?;
        // File-level cfg(test) applies to all helpers in the file.
        if production(&file.attrs) {
            let reasons =
                LineReasons::new(&source, super::line_comments(&source).map(|(line, _)| line));
            self.module(
                &file.items,
                Scope {
                    path,
                    dir,
                    reasons: &reasons,
                    wired: wired && active(&file.attrs),
                },
            )?;
        }
        Ok(())
    }

    fn module(&mut self, items: &[Item], scope: Scope<'_>) -> io::Result<()> {
        let mut tests = std::collections::BTreeMap::new();
        // Use only declared modules, never an unreferenced file beside production code.
        for item in items {
            // Non-module declarations are matched once their siblings have been indexed.
            let Item::Mod(module) = item else { continue };
            self.child(module, &scope, &mut tests)?;
        }
        // One test module cannot discharge obligations for two distinct definitions.
        for function in declarations::functions(items) {
            let evidence = tests.get(&function.module).copied().unwrap_or_default();
            self.review(&scope, &function, evidence);
        }
        Ok(())
    }

    fn child(
        &mut self,
        module: &syn::ItemMod,
        scope: &Scope<'_>,
        tests: &mut std::collections::BTreeMap<String, Evidence>,
    ) -> io::Result<()> {
        let name = module.ident.unraw().to_string();
        let child = scope.dir.join(&name);
        let wired = scope.wired && active(&module.attrs);
        // Test modules provide evidence and do not recursively incur test obligations.
        if name.starts_with("tests_for_") {
            let evidence = self.evidence(module, &child, wired)?;
            tests
                .entry(name)
                .and_modify(|v| *v = Evidence::default())
                .or_insert(evidence);
            return Ok(());
        }
        // Exclude test helpers and nonstandard paths whose ownership cannot be resolved.
        if name.starts_with("test_support_for_")
            || !production(&module.attrs)
            || module.attrs.iter().any(|a| a.path().is_ident("path"))
        {
            return Ok(());
        }
        // Inline and external modules use the same child directory.
        if let Some((_, nested)) = &module.content {
            self.module(
                nested,
                Scope {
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
        let mut options = [child.with_extension("rs"), child.join("mod.rs")]
            .into_iter()
            .filter(|p| self.tree.sources.contains(p));
        let path = options.next()?;
        options.next().is_none().then_some(path)
    }

    fn evidence(&self, module: &syn::ItemMod, child: &Path, wired: bool) -> io::Result<Evidence> {
        // A conditional or disabled test module does not establish an active test.
        if !wired {
            return Ok(Evidence::default());
        }
        // Inline test modules have no separate source file.
        if let Some((_, items)) = &module.content {
            return Ok(self.tests(items));
        }
        // Both missing and ambiguous module paths leave the obligation open.
        let Some(path) = self.child_file(child) else {
            return Ok(Evidence::default());
        };
        let file = parse(&path, &std::fs::read_to_string(self.tree.root.join(&path))?)?;
        // Inner attributes can disable an otherwise connected file.
        if !active(&file.attrs) {
            return Ok(Evidence::default());
        }
        Ok(self.tests(&file.items))
    }

    fn tests(&self, items: &[Item]) -> Evidence {
        // Macro-generated tests cannot simultaneously discharge the unit obligation.
        let unit=items.iter().any(|item|matches!(item,Item::Fn(f) if active(&f.attrs) && f.attrs.iter().any(test_attribute)));
        let property = self.rules.contains(&PROPERTY)
            && items
                .iter()
                .any(|item| matches!(item,Item::Macro(m) if properties::property_test(m)));
        Evidence { unit, property }
    }

    fn review(&mut self, scope: &Scope<'_>, f: &declarations::Function, evidence: Evidence) {
        // Explanations are attached to the production definition, independently per rule.
        for (number, code, kind, present) in [
            (UNIT, "RUST_FUNCTION_UNIT_TEST", "unit", evidence.unit),
            (
                PROPERTY,
                "RUST_FUNCTION_PROPERTY_TEST",
                "property",
                evidence.property,
            ),
        ] {
            // A test only counts through a unique, active route from a Cargo target.
            if !self.rules.contains(&number)
                || scope.reasons.contains(f.first, number)
                || scope.reasons.contains(f.line, number)
                || (f.unique && f.wired && present)
            {
                continue;
            }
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
