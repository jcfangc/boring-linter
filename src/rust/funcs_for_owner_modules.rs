//! theme: owner_modules
//! Match named Rust modules and implementation blocks to declarations resolved by rust-analyzer.

// boring:reason[110] Keep analyzer resolution and nearest-owner decisions next to the crate module map so unresolved references never imply ownership.
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

mod funcs_for_theme_header;

use crate::consts::MODULE_THEME;
use heck::ToSnakeCase;
use syn::{Item, Type, ext::IdentExt};

use super::funcs_for_analyzer::{Analyzer, Definition, Process, file_uri, source_position};
use super::funcs_for_cargo_metadata::{CargoDependency, CargoTarget, workspace_packages};
use super::funcs_for_shared_items::{ModuleRange, check_shared_items};

const MAX_MODULE_DEPTH: usize = 128;
const TYPE: &str = "type_";
const IMPL: &str = "impls_for_";
const FUNCTIONS: &str = "funcs_for_";
const TEST: &str = "tests_for_";
const SUPPORT: &str = "test_support_for_";
const PREFIXES: &[&str] = &[TYPE, IMPL, FUNCTIONS, TEST, SUPPORT];
const MANIFEST: &str = "Cargo.toml";
const ANALYZER: &str = "rust-analyzer";
const SHARED_TARGETS: &[&str] = &["lib", "rlib", "dylib", "cdylib", "staticlib", "bin"];
const INTEGRATION: &str = "test";
const ROOT_NAME: &str = "crate";
const ROOT_ID: usize = 0;
const FIRST_LINE: usize = 1;
const CHILD_STEP: usize = 1;
const TOO_DEEP: &str = "Rust module declarations exceed the traversal depth limit";
const WORD_BREAK: char = '_';
const TYPE_DEFINITION: &str = "textDocument/typeDefinition";
const DEFINITION: &str = "textDocument/definition";
const SCHEME: &str = "file://";
const CFG: &str = "cfg";
const CONDITIONAL: &str = "cfg_attr";
const TESTS: &str = "tests";
const HELPERS: &str = "test_support";
const EXPECT_TEST: &str = "Name a unit-test module tests_for_<target>.";
const EXPECT_HELPER: &str = "Name a test helper module test_support_for_<target>.";
const DOUBLE_SEPARATOR: &str = "__";
const MODULE_SEPARATOR: &str = "::";
const DOC: &str = "doc";

const SCOPE: &str = "scope:";
const TARGET: &str = "target:";
const LOCATION_DOC: &str =
    "Module docs use the mod declaration for scope and the module name for a concrete target.";
const MISSING_FUNCTIONS: &str =
    "Add inner module docs explaining why these functions belong together.";
const MISSING_IMPLS: &str =
    "Add inner module docs explaining why these impls belong to this theme.";
#[cfg(windows)]
const DRIVE_COLON: usize = 2;
#[cfg(windows)]
const DRIVE_START: usize = 1;
#[cfg(windows)]
const DRIVE_MARK: u8 = b':';
const SLASH: char = '/';
const ESCAPE: u8 = b'%';
const HEX_RADIX: u32 = 16;
pub const OWNER_MODULE_DIAGNOSTIC: &str = "RUST_OWNER_MODULE";

/// Locate the actionable module declaration or impl in the selected checkout.
pub struct OwnerModuleFinding {
    pub rule: &'static str,
    pub path: PathBuf,
    pub line: usize,
    pub cause: String,
}

// Indices are assigned in declaration order and remain stable for this Cargo target.
#[derive(Default)]
struct CrateModules {
    modules: Vec<Module>,
    definitions: BTreeMap<Definition, TypeOwner>,
    unresolved: Vec<Unresolved>,
}

// Unresolved declarations still need diagnostics when their parent is selected.
struct Unresolved {
    path: PathBuf,
    line: usize,
    name: String,
}

// Multiple definitions can refer to the same declared owner.
#[derive(PartialEq, Eq)]
struct TypeOwner {
    module: usize,
    name: String,
}

// Preserve every candidate until the full crate has been indexed.
struct Implementation {
    line: usize,
    resolved: Vec<Definition>,
}

// Default collections start empty and are populated once from this module's body.
#[derive(Default)]
struct Module {
    inline_body: Option<proc_macro2::Span>,
    depth: usize,
    name: String,
    parent: Option<usize>,
    path: PathBuf,
    line: usize,
    names: BTreeSet<String>,
    test_targets: BTreeSet<String>,
    grouping_docs: Option<Result<bool, String>>,
    header_issue: Option<funcs_for_theme_header::Issue>,
    types: BTreeSet<String>,
    may_generate_items: bool,
    implementations: Vec<Implementation>,
}

// Inline bodies borrow the same source as their enclosing file.
struct Body<'a> {
    source: &'a str,
    items: &'a [Item],
    attrs: &'a [syn::Attribute],
}

// Prefer declarations in the nearest enclosing scope, then the shortest descent.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
struct Distance {
    up: usize,
    down: usize,
}

// The workspace process is reused while each Cargo target gets an independent graph.
struct Review<'a> {
    root: &'a Path,
    selected: &'a [&'a Path],
    check_ownership: bool,
    shared_rules: &'a [u16],
}

pub fn check_owner_modules(
    root: &Path,
    selected: &[&Path],
    check_ownership: bool,
    shared_rules: &[u16],
) -> io::Result<Vec<OwnerModuleFinding>> {
    let packages = workspace_packages(&root.join(MANIFEST))?;
    let mut process = Process::start(root, &mut std::process::Command::new(ANALYZER))?;
    let review = Review {
        root,
        selected,
        check_ownership,
        shared_rules,
    };
    // boring:reason[24] Sort and deduplicate findings from overlapping Cargo targets within this workspace.
    let mut findings = Vec::new();
    // Each target resolves dependencies in the context of its own package.
    for package in packages {
        // Test targets can have external owners relative to this manifest.
        let package_root = package.manifest_path.parent();
        // The same file can participate in several independently rooted module trees.
        for target in &package.targets {
            // Reuse the live workspace session to avoid reindexing between targets.
            review.target(
                target,
                package_root,
                &package.dependencies,
                &mut process.session,
                &mut findings,
            )?;
        }
    }
    findings.sort_by(|a, b| {
        // Stable report ordering must not depend on Cargo target enumeration.
        a.path
            .cmp(&b.path)
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.rule.cmp(b.rule))
            .then_with(|| a.cause.cmp(&b.cause))
    });
    findings.dedup_by(|a, b| {
        // Preserve different causes or rule codes at the same declaration.
        a.path == b.path && a.line == b.line && a.rule == b.rule && a.cause == b.cause
    });
    Ok(findings)
    // boring:reason[51] Every target contributes before the final in-place sort and duplicate removal.
}

impl Review<'_> {
    fn target(
        &self,
        target: &CargoTarget,
        // boring:reason[50] The optional package root borrows a path and is Copy.
        package_root: Option<&Path>,
        dependencies: &[CargoDependency],
        analyzer: &mut Analyzer,
        findings: &mut Vec<OwnerModuleFinding>,
    ) -> io::Result<()> {
        let entry = &target.src_path;
        let shared = !self.shared_rules.is_empty()
            && target
                .kind
                .iter()
                .any(|kind| SHARED_TARGETS.contains(&kind.as_str()));
        // Skip external sources and test-only targets when only shared-item rules apply.
        if !entry.starts_with(self.root) || !(self.check_ownership || shared) {
            // Avoid loading excluded targets into the ownership graph.
            return Ok(());
        }
        let mut layout = CrateModules::default();
        layout.load(
            self.root,
            analyzer,
            Module {
                name: ROOT_NAME.into(),
                path: entry.clone(),
                line: FIRST_LINE,
                ..Module::default()
            },
        )?;
        // The owner rule also covers integration test targets.
        if self.check_ownership {
            // Database tests use their package root to locate external operation owners.
            let integration_root =
                package_root.filter(|_| target.kind.iter().any(|kind| kind == INTEGRATION));
            findings.extend(layout.check(self.root, self.selected, integration_root));
        }
        // Cross-module sharing is meaningful only for production crate targets.
        if shared {
            // Stream indexed ranges directly into document grouping.
            let modules = layout
                .modules
                .iter()
                .enumerate()
                // boring:reason[26] enumerate yields the module ID and corresponding declaration together.
                .map(|(id, module)| ModuleRange {
                    id,
                    path: &module.path,
                    body: module.inline_body,
                    depth: module.depth,
                    root_child: module.parent == Some(ROOT_ID) && module.inline_body.is_none(),
                    name: &module.name,
                });
            findings.extend(check_shared_items(
                self.root,
                entry,
                modules,
                dependencies,
                self.selected,
                analyzer,
                self.shared_rules,
            )?);
        }
        Ok(())
        // boring:reason[51] Build one target graph, then borrow it for both checks until all module ranges have been consumed.
    }
}

impl CrateModules {
    fn load(
        &mut self,
        root: &Path,
        analyzer: &mut Analyzer,
        // boring:reason[50] Move the module and its owned path directly into the crate graph.
        module: Module,
    ) -> io::Result<()> {
        // Reject recursive file chains before opening the next file.
        if module.depth >= MAX_MODULE_DEPTH {
            // Keep traversal bounded even if a generated module links back to its parent.
            return Err(io::Error::other(TOO_DEEP));
        }
        let source = std::fs::read_to_string(&module.path)?;
        let file = syn::parse_file(&source).map_err(io::Error::other)?;
        self.add_module(
            root,
            analyzer,
            module,
            &Body {
                source: &source,
                items: &file.items,
                attrs: &file.attrs,
            },
        )
    }

    fn add_module(
        &mut self,
        root: &Path,
        analyzer: &mut Analyzer,
        // boring:reason[50] Fill this newly owned module before storing it once at its stable index.
        mut module: Module,
        body: &Body<'_>,
    ) -> io::Result<()> {
        // Inline modules can reach the limit without opening a new source file.
        if module.depth >= MAX_MODULE_DEPTH {
            // Use the same bound for inline and external recursion.
            return Err(io::Error::other(TOO_DEEP));
        }
        let id = self.modules.len();
        let uri = file_uri(&module.path);
        let name = &module.name;
        module.grouping_docs = name
            .strip_prefix(FUNCTIONS)
            .map(|suffix| check_grouping_docs(body.attrs, suffix, true))
            .or_else(|| {
                // Impl groups may opt into a documented theme.
                name.strip_prefix(IMPL)
                    .map(|suffix| check_grouping_docs(body.attrs, suffix, false))
            });
        // A more specific suffix, placeholder or obsolete-field diagnostic already owns a malformed declaration.
        if !matches!(module.grouping_docs, Some(Err(_))) {
            // Check declared themes even when this module lacks a grouped-function prefix.
            module.header_issue = funcs_for_theme_header::check_header(body, module.inline_body);
        }
        // boring:reason[24] Keep unique test owners for repeated sibling lookups, bounded by the function count in this body.
        module.test_targets = super::funcs_for_function_tests::declarations::functions(body.items)
            .into_iter()
            .filter(|f| f.unique)
            .map(|f| f.module)
            .collect();
        module.may_generate_items = body
            .items
            .iter()
            .any(|item| matches!(item,Item::Macro(call) if call.ident.is_none()));
        // Publish the parent index before descending into nested declarations.
        for item in body.items {
            // Named items and impl targets require different sources of evidence.
            self.index_item(id, &mut module, body.source, &uri, analyzer, item)?;
        }
        self.modules.push(module);
        let children = body.items.iter().filter_map(|item| {
            // Only mod declarations extend the crate tree.
            let Item::Mod(child) = item else {
                // Ordinary items were already indexed above.
                return None;
            };
            Some(child)
        });
        // Recursion uses the parent ID because pushing children may move the module vector.
        for child in children {
            // Keep resolution in source order for deterministic query and diagnostic ordering.
            self.child(root, analyzer, id, body.source, &uri, child)?;
        }
        Ok(())
    }

    fn index_item(
        &mut self,
        id: usize,
        module: &mut Module,
        source: &str,
        uri: &str,
        analyzer: &mut Analyzer,
        item: &Item,
    ) -> io::Result<()> {
        // Named declarations own their normalized names even when there is no type definition.
        if let Some(ident) = declaration(item) {
            // Raw identifiers resolve by their unescaped spelling.
            let name = ident.unraw().to_string();
            let snake = name.to_snake_case();
            // Functions can own tests and helpers but cannot own a Self type.
            if !matches!(item, Item::Fn(_)) {
                // Use the source token, not a text search, to key semantic resolution.
                let position = source_position(source, ident.span().start());
                self.definitions.insert(
                    Definition {
                        uri: uri.into(),
                        position,
                    },
                    TypeOwner {
                        module: id,
                        name: snake.clone(),
                    },
                );
                // Type modules expect a conventional Rust type spelling.
                if name.starts_with(char::is_uppercase) && !name.contains(WORD_BREAK) {
                    // The local spelling validates type_<name> without a server query.
                    module.types.insert(snake.clone());
                }
            }
            module.names.insert(snake);
        }
        // A qualified or parenthesized type still resolves at its final path component.
        if let Item::Impl(item) = item
            && let Type::Path(syn::TypePath { path, .. }) =
                super::funcs_for_named_results::unparenthesized(&item.self_ty)
            && let Some(segment) = path.segments.last()
        {
            // Resolve aliases to the declared type before falling back to ordinary definitions.
            let start = segment.ident.span().start();
            let resolved = analyzer.definition(&module.path, source, start, TYPE_DEFINITION)?;
            // Some targets only provide definition locations.
            let resolved = if resolved.is_empty() {
                // Query the same token to avoid mixing the trait and Self type.
                analyzer.definition(&module.path, source, start, DEFINITION)?
            } else {
                // Keep every semantic candidate until owner ambiguity can be checked.
                resolved
            };
            module.implementations.push(Implementation {
                line: start.line,
                resolved,
            });
        }
        Ok(())
    }

    fn child(
        &mut self,
        root: &Path,
        analyzer: &mut Analyzer,
        parent: usize,
        source: &str,
        uri: &str,
        child: &syn::ItemMod,
    ) -> io::Result<()> {
        let name = child.ident.unraw().to_string();
        let start = child.ident.span().start();
        let enclosing = &self.modules[parent];
        let depth = enclosing.depth + CHILD_STEP;
        let path = &enclosing.path;
        // An inline child shares its parent's file and has a smaller body span.
        // boring:reason[26] syn::ItemMod pairs the braces with the enclosed items.
        if let Some((brace, items)) = &child.content {
            // Store the exact brace span so nested references select the deepest scope.
            let module = Module {
                inline_body: Some(brace.span.join()),
                depth,
                name,
                parent: Some(parent),
                path: path.clone(),
                line: start.line,
                ..Module::default()
            };
            return self.add_module(
                root,
                analyzer,
                module,
                &Body {
                    source,
                    items,
                    attrs: &child.attrs,
                },
            );
        }
        let mut definitions = analyzer.definition(path, source, start, DEFINITION)?;
        definitions
            .retain(|definition| definition.uri.starts_with(SCHEME) && definition.uri != uri);
        definitions.sort();
        definitions.dedup();
        // Only a unique, existing local file can own an external module.
        if let [definition] = definitions.as_slice()
            && let Some(file) = uri_path(&definition.uri)
            && file.starts_with(root)
            && file.is_file()
        {
            // External files own their first line and start a separate syntax tree.
            self.load(
                root,
                analyzer,
                Module {
                    depth,
                    name,
                    parent: Some(parent),
                    path: file,
                    line: FIRST_LINE,
                    ..Module::default()
                },
            )?;
        } else if PREFIXES.iter().any(|prefix| name.starts_with(prefix))
            && !child
                .attrs
                .iter()
                .any(|attr| attr.path().is_ident(CFG) || attr.path().is_ident(CONDITIONAL))
        {
            // Conditional declarations may be inactive under this toolchain's feature set.
            self.unresolved.push(Unresolved {
                path: path.clone(),
                line: start.line,
                name,
            });
        }
        Ok(())
        // boring:reason[51] Normalize the returned locations in place until a unique file can be selected.
    }

    fn check(
        &self,
        root: &Path,
        selected: &[&Path],
        // boring:reason[50] An optional borrowed package path is Copy.
        integration_root: Option<&Path>,
    ) -> Vec<OwnerModuleFinding> {
        // boring:reason[24] Return the target's placement findings for workspace-wide sorting and deduplication.
        let mut findings = Vec::new();
        // Consider each declaration in its own indexed scope.
        // boring:reason[26] enumerate couples each module with the stable index used by the owner graph.
        for (id, module) in self.modules.iter().enumerate() {
            // boring:reason[25] A target may contain dependencies outside the selected root.
            let Ok(relative) = module.path.strip_prefix(root) else {
                // No repository-relative location exists for this document.
                continue;
            };
            // boring:reason[25] Unselected owners remain in the resolution graph without emitting findings.
            if !selected.contains(&relative) {
                // Selection controls reporting, not declaration discovery.
                continue;
            }
            // Layout evidence points into the selected source rather than the parent's mod declaration.
            // boring:reason[25] Only explicitly declared themes opt into header order.
            if let Some(issue) = &module.header_issue {
                // Preserve the precise line so patch filtering sees the misplaced comment.
                findings.push(OwnerModuleFinding {
                    rule: OWNER_MODULE_DIAGNOSTIC,
                    path: relative.to_owned(),
                    line: issue.line,
                    cause: issue.cause.into(),
                });
            }
            // Database integration files have external owners governed by rules 61–63.
            let database_test = module.inline_body.is_none()
                && integration_root
                    .and_then(|base| module.path.strip_prefix(base).ok())
                    .is_some_and(|path| super::funcs_for_database_tests::test_rule(path).is_some());
            // boring:reason[25] Emit module placement findings only for locally owned targets.
            if !database_test && let Some(cause) = self.named_location(id) {
                // Point at the declaration instead of the referenced owner.
                findings.push(OwnerModuleFinding {
                    rule: OWNER_MODULE_DIAGNOSTIC,
                    path: relative.to_owned(),
                    line: module.line,
                    cause,
                });
            }
            findings.extend(module.implementations.iter().filter_map(|implementation| {
                // Impl evidence belongs to the Self token and can differ from the module declaration.
                let cause = self.impl_location(id, implementation)?;
                Some(OwnerModuleFinding {
                    rule: OWNER_MODULE_DIAGNOSTIC,
                    path: relative.to_owned(),
                    line: implementation.line,
                    cause,
                })
            }));
        }
        findings.extend(self.unresolved.iter().filter_map(|missing| {
            // Unresolved module declarations still have a reportable site in the parent source.
            let path = missing.path.strip_prefix(root).ok()?;
            selected.contains(&path).then(|| OwnerModuleFinding {
                rule: OWNER_MODULE_DIAGNOSTIC,
                path: path.to_owned(),
                line: missing.line,
                cause: format!("rust-analyzer could not resolve module {:?}.", missing.name),
            })
        }));
        findings
        // boring:reason[51] Combine resolved and unresolved declaration sites before returning the target report.
    }

    fn impl_location(&self, id: usize, implementation: &Implementation) -> Option<String> {
        let resolved = &implementation.resolved;
        let owner = self.definitions.get(resolved.first()?)?;
        // Distinct candidates or an external target cannot establish a unique local owner.
        if !resolved
            .iter()
            .all(|key| self.definitions.get(key) == Some(owner))
        {
            // Repeated locations for one owner are harmless.
            return None;
        }
        // An implementation can live alongside its type or in any descendant.
        if !self.ancestors(id).any(|ancestor| ancestor == owner.module) {
            // Show the full path because short names may collide.
            return Some(format!(
                "This impl belongs in {} or one of its child modules.",
                self.name_of(owner.module)
            ));
        }
        self.ancestors(id).find_map(|ancestor| {
            // A concrete impls_for_ scope further constrains all descendants.
            let module = &self.modules[ancestor];
            let expected = module.name.strip_prefix(IMPL)?;
            (matches!(module.grouping_docs, Some(Ok(false))) && expected != owner.name).then(|| {
                // Include both the declared group and the actual Self type.
                format!(
                    "{} declares impls for {expected:?}, but this impl has Self type {:?}.",
                    module.name, owner.name
                )
            })
        })
    }

    fn named_location(&self, id: usize) -> Option<String> {
        let module = &self.modules[id];
        // Bare test buckets conceal the intended owner.
        if module.name == TESTS {
            // Direct tests name the production symbol.
            return Some(EXPECT_TEST.into());
        }
        // Test support has a distinct prefix to avoid implying coverage.
        if module.name == HELPERS {
            // A support module should be reusable by the named owner's tests.
            return Some(EXPECT_HELPER.into());
        }
        let prefix = *PREFIXES
            .iter()
            .find(|prefix| module.name.starts_with(**prefix))?;
        let suffix = module.name.strip_prefix(prefix)?;
        // Only function groups have a multi-target theme syntax.
        if suffix.contains(DOUBLE_SEPARATOR) && prefix != FUNCTIONS {
            // Require an unambiguous concrete target.
            return Some(format!("{prefix} declares one target."));
        }
        // Compare against the normalized Rust spelling, including the first character.
        if suffix != suffix.to_snake_case()
            || !suffix.starts_with(|ch: char| ch.is_ascii_lowercase())
        {
            // Empty and numeric-leading suffixes cannot identify an owner.
            return Some(format!("Use {prefix}<snake_case_name> as the module name."));
        }
        // Type declarations must be visible in the module unless a macro may supply them.
        if prefix == TYPE {
            // Type modules define their own owner.
            return (!module.types.contains(suffix) && !module.may_generate_items)
                .then(|| format!("Declare type {suffix:?} in its owner module."));
        }
        // Methods and trait defaults have test owners that are absent from the top-level name set.
        if matches!(prefix, TEST | SUPPORT)
            && module.parent.is_some_and(|parent| {
                // Use the same disambiguation as the dedicated function test checks.
                let parent = &self.modules[parent];
                parent.test_targets.contains(&format!("{TEST}{suffix}"))
            })
        {
            // A uniquely named test target in the direct parent is sufficient.
            return None;
        }
        // A documented theme groups related behavior without a single declared owner.
        match &module.grouping_docs {
            // Valid themes need no synthetic declaration.
            Some(Ok(true)) => return None,
            // Surface a documentation issue before trying a different interpretation.
            Some(Err(cause)) => return Some(cause.clone()),
            // Concrete groups proceed to lexical ownership resolution.
            _ => {}
        }
        // The linter cannot choose between two equally close declarations.
        let Some(owner) = self.resolve_owner(id, suffix) else {
            // Implementation groups can explicitly declare a documented theme.
            return Some(if prefix == IMPL {
                // Offer the documented theme option for a group covering several types.
                format!(
                    "The declared owner {suffix:?} is missing or ambiguous. For a theme, document `theme: {suffix}` and explain why these impls belong together."
                )
            } else {
                // The other concrete prefixes require a local declaration.
                format!("The declared owner {suffix:?} is missing or ambiguous.")
            });
        };
        let valid = module.parent == Some(owner)
            || (prefix == IMPL && self.ancestors(id).any(|ancestor| ancestor == owner));
        (!valid).then(|| format!("Declare {} under {}.", module.name, self.name_of(owner)))
    }

    fn resolve_owner(&self, id: usize, target: &str) -> Option<usize> {
        let modules = &self.modules;
        let parent = modules[id].parent?;
        let origin = modules[parent].depth;
        let mut nearest = None;
        let mut owner = None;
        // Inspect only matching declarations, without building a candidate vector.
        // boring:reason[26] enumerate pairs the module's graph index with its declared names.
        for (other, module) in self.modules.iter().enumerate() {
            // boring:reason[25] Exclude the requesting module and every declaration in its subtree.
            if !(module.name == target || module.names.contains(target))
                || self.ancestors(other).any(|ancestor| ancestor == id)
            {
                // A declaration cannot establish its own parent's placement.
                continue;
            }
            // Align both paths by depth, then advance together to the first shared ancestor.
            let common = self
                .ancestors(parent)
                .skip(origin.saturating_sub(module.depth))
                .zip(
                    self.ancestors(other)
                        .skip(module.depth.saturating_sub(origin)),
                )
                .find_map(|pair| (pair.0 == pair.1).then_some(pair.0))?;
            let depth = modules[common].depth;
            let distance = Distance {
                up: origin - depth,
                down: module.depth - depth,
            };
            // boring:reason[25] A nearer declaration supersedes every earlier tie.
            if nearest.is_none_or(|best| distance < best) {
                // Keep only the best distance and its current unique owner.
                nearest = Some(distance);
                owner = Some(other);
                continue;
            }
            // boring:reason[25] A second owner at this exact distance cancels the previous unique answer.
            if nearest == Some(distance) {
                // Equal candidates must not depend on traversal order.
                owner = None;
            }
        }
        owner
        // boring:reason[51] Candidate identity can change until the final match establishes uniqueness.
    }

    fn ancestors(&self, id: usize) -> impl Iterator<Item = usize> + '_ {
        let modules = &self.modules;
        std::iter::successors(Some(id), move |id| modules[*id].parent)
    }

    fn name_of(&self, id: usize) -> String {
        let modules = &self.modules;
        // boring:reason[24] Reverse this bounded leaf-to-root chain once to print a root-first module path.
        let mut names: Vec<_> = self
            .ancestors(id)
            .map(|ancestor| modules[ancestor].name.as_str())
            .collect();
        names.reverse();
        names.join(MODULE_SEPARATOR)
        // boring:reason[51] Reverse the collected references in place immediately before joining them.
    }
}

fn inner_doc(attribute: &syn::Attribute) -> Option<String> {
    // Only inner doc comments describe the module body.
    if !matches!(attribute.style, syn::AttrStyle::Inner(_)) || !attribute.path().is_ident(DOC) {
        // Outer comments may document the next item.
        return None;
    }
    // Explicit doc attributes must supply a value.
    let syn::Meta::NameValue(meta) = &attribute.meta else {
        // Lists can contain doc options without explanatory text.
        return None;
    };
    // Expanding macros would require executing project-specific code.
    let syn::Expr::Lit(expression) = &meta.value else {
        // No literal text can be read here.
        return None;
    };
    // Only string literals carry the grouping declaration.
    let syn::Lit::Str(text) = &expression.lit else {
        // Ignore unrelated literal types.
        return None;
    };
    Some(text.value())
}

fn check_grouping_docs(
    attrs: &[syn::Attribute],
    suffix: &str,
    functions: bool,
) -> Result<bool, String> {
    let mut theme = false;
    let mut explanation = false;
    // Visit one decoded attribute at a time, including multiline block comments.
    for doc in attrs.iter().filter_map(inner_doc) {
        // Field declarations are scoped to the whole module across all inner comments.
        for line in doc.lines().map(str::trim) {
            // boring:reason[25] Exactly one theme field is permitted and its value must match the suffix.
            if let Some(value) = line.strip_prefix(MODULE_THEME) {
                // boring:reason[25] Only the first matching field can establish the theme.
                if theme || value.trim() != suffix {
                    // Different spellings and repeated fields both create ambiguity.
                    return Err(format!(
                        "Declare exactly one module doc field `theme: {suffix}`."
                    ));
                }
                theme = true;
                continue;
            }
            // boring:reason[25] Reject obsolete fields as soon as they appear, even after a valid theme.
            if line.starts_with(SCOPE) || line.starts_with(TARGET) {
                // Avoid a second source of truth for scope and target.
                return Err(LOCATION_DOC.into());
            } else {
                // Only substantive free text explains why the items belong together.
                explanation |= crate::general::type_intent_boundaries::has_intent_text(line);
            }
        }
    }
    // Function groups always require an explanation, including concrete owner modules.
    if !explanation && functions {
        // Provide feedback specific to grouped functions.
        return Err(MISSING_FUNCTIONS.into());
    }
    // Implementation themes need evidence beyond the declared theme name.
    if !explanation && theme {
        // Concrete impl ownership can otherwise be checked from the Self type.
        return Err(MISSING_IMPLS.into());
    }
    Ok(theme)
    // boring:reason[51] Either field may appear in the last doc attribute, so validate after all lines are read.
}

fn declaration(item: &Item) -> Option<&syn::Ident> {
    // Only named types and free functions establish owners for the supported prefixes.
    match item {
        // A struct can own inherent and trait impls.
        Item::Struct(item) => Some(&item.ident),
        // Variants belong to their enum's declaration.
        Item::Enum(item) => Some(&item.ident),
        // Union fields share the enclosing union's identity.
        Item::Union(item) => Some(&item.ident),
        // A trait can own its default method tests.
        Item::Trait(item) => Some(&item.ident),
        // Named aliases are explicit lexical declarations.
        Item::Type(item) => Some(&item.ident),
        // A free function is a concrete target for its test module.
        Item::Fn(syn::ItemFn { sig, .. }) => Some(&sig.ident),
        // Imports and anonymous impls cannot introduce a separate owner.
        _ => None,
    }
}

fn uri_path(uri: &str) -> Option<PathBuf> {
    let encoded = uri.strip_prefix(SCHEME)?;
    // Accept only absolute local file URIs.
    if !encoded.starts_with(SLASH) {
        // A remote authority must not become a repository path.
        return None;
    }
    // boring:reason[24] Validate UTF-8 once after decoding percent escapes. Output is bounded by the encoded URI length.
    let mut bytes = Vec::with_capacity(encoded.len());
    let mut input = encoded.as_bytes().iter().copied();
    // Each escape consumes two more bytes than a literal character.
    while let Some(byte) = input.next() {
        // boring:reason[25] Percent-encoded bytes must be decoded before validating Unicode.
        if byte == ESCAPE {
            // Incomplete or nonhexadecimal sequences invalidate this location.
            let high = char::from(input.next()?).to_digit(HEX_RADIX)?;
            let low = char::from(input.next()?).to_digit(HEX_RADIX)?;
            bytes.push((high * HEX_RADIX + low) as u8);
        } else {
            // Preserve local path separators and unescaped bytes.
            bytes.push(byte);
        }
    }
    let decoded = String::from_utf8(bytes).ok()?;
    // Windows file URIs prefix a drive letter with a URI-only slash.
    #[cfg(windows)]
    if decoded.as_bytes().get(DRIVE_COLON) == Some(&DRIVE_MARK) {
        // Keep the drive while dropping the URI separator.
        return Some(PathBuf::from(&decoded[DRIVE_START..]));
    }
    Some(PathBuf::from(decoded))
    // boring:reason[51] The cursor and output buffer advance together until UTF-8 validation consumes the decoded bytes.
}

#[cfg(test)]
mod test_support_for_crate_modules;

#[cfg(test)]
mod tests_for_ancestors;

#[cfg(test)]
mod tests_for_check;

#[cfg(test)]
mod tests_for_check_grouping_docs;

#[cfg(test)]
mod tests_for_declaration;

#[cfg(test)]
mod tests_for_impl_location;

#[cfg(test)]
mod tests_for_inner_doc;

#[cfg(test)]
mod tests_for_name_of;

#[cfg(test)]
mod tests_for_named_location;

#[cfg(test)]
mod tests_for_resolve_owner;

#[cfg(test)]
mod tests_for_uri_path;

#[cfg(test)]
mod tests_for_add_module;

#[cfg(test)]
mod tests_for_check_owner_modules;

#[cfg(test)]
mod tests_for_child;

#[cfg(test)]
mod tests_for_index_item;

#[cfg(test)]
mod tests_for_load;

#[cfg(test)]
mod tests_for_target;
