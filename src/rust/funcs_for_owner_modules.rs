//! Check declared Rust module ownership using definitions resolved by rust-analyzer.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use heck::ToSnakeCase;
use syn::{Item, Type, ext::IdentExt};

use super::funcs_for_analyzer::{Analyzer, Definition, file_uri, source_position};
use super::funcs_for_cargo_metadata::workspace_packages;
use super::funcs_for_shared_items::{ModuleRange, check_shared_items};

const MAX_MODULE_DEPTH: usize = 128;
const PREFIXES: &[&str] = &[
    "type_",
    "impls_for_",
    "funcs_for_",
    "tests_for_",
    "test_support_for_",
];

pub const OWNER_MODULE_DIAGNOSTIC: &str = "RUST_OWNER_MODULE";

pub struct OwnerModuleFinding {
    pub rule: &'static str,
    pub path: PathBuf,
    pub line: usize,
    pub cause: String,
}

#[derive(Default)]
struct CrateModules {
    modules: Vec<Module>,
    definitions: BTreeMap<Definition, TypeOwner>,
    unresolved: Vec<(PathBuf, usize, String)>,
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct TypeOwner {
    module: usize,
    name: String,
}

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
    types: BTreeSet<String>,
    may_generate_items: bool,
    implementations: Vec<(usize, Vec<Definition>)>,
}

pub fn check_owner_modules(
    root: &Path,
    selected: &[&Path],
    check_ownership: bool,
    shared_rules: &[u16],
) -> io::Result<Vec<OwnerModuleFinding>> {
    let packages = workspace_packages(&root.join("Cargo.toml"))?;
    let mut analyzer = Analyzer::start(root)?;
    let mut findings = Vec::new();
    for package in packages {
        for target in package.targets {
            let entry = target.src_path;
            let shared = !shared_rules.is_empty()
                && target.kind.iter().any(|kind| {
                    matches!(
                        kind.as_str(),
                        "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "bin"
                    )
                });
            if !entry.starts_with(root) || !(check_ownership || shared) {
                continue;
            }
            let mut layout = CrateModules::default();
            layout.load(root, &mut analyzer, &entry, "crate".to_owned(), None, 1, 0)?;
            if check_ownership {
                let integration_root = target
                    .kind
                    .iter()
                    .any(|kind| kind == "test")
                    .then(|| package.manifest_path.parent())
                    .flatten();
                findings.extend(layout.check(root, selected, integration_root));
            }
            if shared {
                let modules = layout
                    .modules
                    .iter()
                    .map(|module| ModuleRange {
                        path: &module.path,
                        body: module.inline_body,
                        depth: module.depth,
                        root_child: module.parent == Some(0) && module.inline_body.is_none(),
                        name: &module.name,
                    })
                    .collect();
                findings.extend(check_shared_items(
                    root,
                    &entry,
                    modules,
                    &package.dependencies,
                    selected,
                    &mut analyzer,
                    shared_rules,
                )?);
            }
        }
    }
    findings.sort_by(|a, b| {
        (&a.path, a.line, a.rule, &a.cause).cmp(&(&b.path, b.line, b.rule, &b.cause))
    });
    findings.dedup_by(|a, b| {
        a.path == b.path && a.line == b.line && a.rule == b.rule && a.cause == b.cause
    });
    Ok(findings)
}

impl CrateModules {
    #[allow(clippy::too_many_arguments)]
    fn load(
        &mut self,
        root: &Path,
        analyzer: &mut Analyzer,
        path: &Path,
        name: String,
        parent: Option<usize>,
        line: usize,
        depth: usize,
    ) -> io::Result<()> {
        if depth >= MAX_MODULE_DEPTH {
            return Err(io::Error::other(
                "Rust module declarations exceed the traversal depth limit",
            ));
        }
        let source = std::fs::read_to_string(path)?;
        let file = syn::parse_file(&source).map_err(io::Error::other)?;
        self.add_module(
            root,
            analyzer,
            path,
            &source,
            &file.items,
            &file.attrs,
            name,
            parent,
            line,
            depth,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn add_module(
        &mut self,
        root: &Path,
        analyzer: &mut Analyzer,
        path: &Path,
        source: &str,
        items: &[Item],
        attrs: &[syn::Attribute],
        name: String,
        parent: Option<usize>,
        line: usize,
        depth: usize,
    ) -> io::Result<()> {
        if depth >= MAX_MODULE_DEPTH {
            return Err(io::Error::other(
                "Rust module declarations exceed the traversal depth limit",
            ));
        }
        let id = self.modules.len();
        let uri = file_uri(path);
        let grouping_docs = name
            .strip_prefix("funcs_for_")
            .map(|suffix| (suffix, true))
            .or_else(|| {
                name.strip_prefix("impls_for_")
                    .map(|suffix| (suffix, false))
            })
            .map(|(suffix, functions)| check_grouping_docs(attrs, suffix, functions));
        let mut module = Module {
            inline_body: None,
            depth,
            name,
            parent,
            path: path.to_owned(),
            line,
            names: BTreeSet::new(),
            test_targets: super::funcs_for_function_tests::declarations::functions(items)
                .into_iter()
                .filter(|f| f.unique)
                .map(|f| f.module)
                .collect(),
            grouping_docs,
            types: BTreeSet::new(),
            may_generate_items: items
                .iter()
                .any(|item| matches!(item, Item::Macro(item) if item.ident.is_none())),
            implementations: Vec::new(),
        };
        for item in items {
            if let Some(ident) = declaration(item) {
                let name = ident.unraw().to_string();
                let snake_name = name.to_snake_case();
                if !matches!(item, Item::Fn(_)) {
                    if name.starts_with(char::is_uppercase) && !name.contains('_') {
                        module.types.insert(snake_name.clone());
                    }
                    let (line, character) = source_position(source, ident.span().start());
                    self.definitions.insert(
                        Definition {
                            uri: uri.clone(),
                            line,
                            character,
                        },
                        TypeOwner {
                            module: id,
                            name: snake_name.clone(),
                        },
                    );
                }
                module.names.insert(snake_name);
            }
            if let Item::Impl(item) = item
                && let Type::Path(target) =
                    super::funcs_for_named_results::unparenthesized(&item.self_ty)
                && let Some(segment) = target.path.segments.last()
            {
                let start = segment.ident.span().start();
                let mut definitions =
                    analyzer.definition(path, source, start, "textDocument/typeDefinition")?;
                if definitions.is_empty() {
                    definitions =
                        analyzer.definition(path, source, start, "textDocument/definition")?;
                }
                module.implementations.push((start.line, definitions));
            }
        }
        self.modules.push(module);
        for item in items {
            let Item::Mod(child) = item else { continue };
            let name = child.ident.unraw().to_string();
            let start = child.ident.span().start();
            if let Some((brace, items)) = &child.content {
                let child_id = self.modules.len();
                self.add_module(
                    root,
                    analyzer,
                    path,
                    source,
                    items,
                    &child.attrs,
                    name,
                    Some(id),
                    start.line,
                    depth + 1,
                )?;
                self.modules[child_id].inline_body = Some(brace.span.join());
                continue;
            }
            let mut definitions =
                analyzer.definition(path, source, start, "textDocument/definition")?;
            definitions.retain(|definition| {
                definition.uri.starts_with("file://") && definition.uri != uri
            });
            definitions.sort();
            definitions.dedup();
            if let [definition] = definitions.as_slice()
                && let Some(file) = uri_path(&definition.uri)
                && file.starts_with(root)
                && file.is_file()
            {
                self.load(root, analyzer, &file, name, Some(id), 1, depth + 1)?;
            } else if PREFIXES.iter().any(|prefix| name.starts_with(prefix))
                && !child
                    .attrs
                    .iter()
                    .any(|attr| attr.path().is_ident("cfg") || attr.path().is_ident("cfg_attr"))
            {
                self.unresolved.push((path.to_owned(), start.line, name));
            }
        }
        Ok(())
    }

    fn check(
        &self,
        root: &Path,
        selected: &[&Path],
        integration_root: Option<&Path>,
    ) -> Vec<OwnerModuleFinding> {
        let mut findings = Vec::new();
        for (id, module) in self.modules.iter().enumerate() {
            let Ok(relative) = module.path.strip_prefix(root) else {
                continue;
            };
            if !selected.contains(&relative) {
                continue;
            }
            // Database integration files have owners outside the test crate (rules 61–63).
            let database_test = module.inline_body.is_none()
                && integration_root
                    .and_then(|base| module.path.strip_prefix(base).ok())
                    .is_some_and(|path| super::funcs_for_database_tests::test_rule(path).is_some());
            if !database_test && let Some(cause) = self.named_location(id) {
                findings.push(OwnerModuleFinding {
                    rule: OWNER_MODULE_DIAGNOSTIC,
                    path: relative.to_owned(),
                    line: module.line,
                    cause,
                });
            }
            for (line, resolved) in &module.implementations {
                let Some(owners) = resolved
                    .iter()
                    .map(|location| self.definitions.get(location))
                    .collect::<Option<BTreeSet<_>>>()
                else {
                    continue;
                };
                let owners: Vec<_> = owners.into_iter().collect();
                let [owner] = owners.as_slice() else { continue };
                let ancestors = self.ancestors(id);
                let cause = if !ancestors.contains(&owner.module) {
                    Some(format!(
                        "This impl belongs in {} or one of its child modules.",
                        self.name_of(owner.module)
                    ))
                } else {
                    ancestors.iter().find_map(|ancestor| {
                        let module = &self.modules[*ancestor];
                        let expected = module.name.strip_prefix("impls_for_")?;
                        (matches!(module.grouping_docs, Some(Ok(false))) && expected != owner.name).then(|| format!(
                            "{} declares impls for {expected:?}, but this impl has Self type {:?}.",
                            module.name, owner.name
                        ))
                    })
                };
                if let Some(cause) = cause {
                    findings.push(OwnerModuleFinding {
                        rule: OWNER_MODULE_DIAGNOSTIC,
                        path: relative.to_owned(),
                        line: *line,
                        cause,
                    });
                }
            }
        }
        for (path, line, name) in &self.unresolved {
            if let Ok(relative) = path.strip_prefix(root)
                && selected.contains(&relative)
            {
                findings.push(OwnerModuleFinding {
                    rule: OWNER_MODULE_DIAGNOSTIC,
                    path: relative.to_owned(),
                    line: *line,
                    cause: format!("rust-analyzer could not resolve module {name:?}."),
                });
            }
        }
        findings
    }

    fn named_location(&self, id: usize) -> Option<String> {
        let module = &self.modules[id];
        if module.name == "tests" {
            return Some("Name a unit-test module tests_for_<target>.".into());
        }
        if module.name == "test_support" {
            return Some("Name a test helper module test_support_for_<target>.".into());
        }
        let (prefix, suffix) = PREFIXES.iter().find_map(|prefix| {
            module
                .name
                .strip_prefix(prefix)
                .map(|suffix| (*prefix, suffix))
        })?;
        if suffix.contains("__") && prefix != "funcs_for_" {
            return Some(format!("{prefix} declares one target."));
        }
        if suffix != suffix.to_snake_case()
            || !suffix.starts_with(|ch: char| ch.is_ascii_lowercase())
        {
            return Some(format!("Use {prefix}<snake_case_name> as the module name."));
        }
        if prefix == "type_" {
            return (!module.types.contains(suffix) && !module.may_generate_items)
                .then(|| format!("Declare type {suffix:?} in its owner module."));
        }
        // A test module for a method belongs beside its impl or trait declaration.
        if matches!(prefix, "tests_for_" | "test_support_for_")
            && module.parent.is_some_and(|parent| {
                self.modules[parent]
                    .test_targets
                    .contains(&format!("tests_for_{suffix}"))
            })
        {
            return None;
        }
        match &module.grouping_docs {
            Some(Ok(true)) => return None,
            Some(Err(cause)) => return Some(cause.clone()),
            _ => {}
        }
        let Some(owner) = self.resolve_owner(id, suffix) else {
            return Some(if prefix == "impls_for_" {
                format!(
                    "The declared owner {suffix:?} is missing or ambiguous. For a theme, document `theme: {suffix}` and explain why these impls belong together."
                )
            } else {
                format!("The declared owner {suffix:?} is missing or ambiguous.")
            });
        };
        let valid = module.parent == Some(owner)
            || (prefix == "impls_for_" && self.ancestors(id).contains(&owner));
        (!valid).then(|| format!("Declare {} under {}.", module.name, self.name_of(owner)))
    }

    fn resolve_owner(&self, id: usize, target: &str) -> Option<usize> {
        let scope = self.ancestors(self.modules[id].parent?);
        let candidates: Vec<_> = self
            .modules
            .iter()
            .enumerate()
            .filter_map(|(other, module)| {
                if self.ancestors(other).contains(&id)
                    || !(module.name == target || module.names.contains(target))
                {
                    return None;
                }
                let ancestors = self.ancestors(other);
                let distance = scope
                    .iter()
                    .position(|ancestor| ancestors.contains(ancestor))?;
                let depth = ancestors
                    .iter()
                    .position(|ancestor| *ancestor == scope[distance])?;
                Some(((distance, depth), other))
            })
            .collect();
        let distance = candidates.iter().map(|(distance, _)| *distance).min()?;
        let mut nearest = candidates
            .into_iter()
            .filter(|(other, _)| *other == distance);
        let owner = nearest.next()?.1;
        nearest.next().is_none().then_some(owner)
    }

    fn ancestors(&self, id: usize) -> Vec<usize> {
        std::iter::successors(Some(id), |id| self.modules[*id].parent).collect()
    }

    fn name_of(&self, id: usize) -> String {
        self.ancestors(id)
            .iter()
            .rev()
            .map(|id| self.modules[*id].name.as_str())
            .collect::<Vec<_>>()
            .join("::")
    }
}

fn inner_doc(attribute: &syn::Attribute) -> Option<String> {
    if !matches!(attribute.style, syn::AttrStyle::Inner(_)) || !attribute.path().is_ident("doc") {
        return None;
    }
    let syn::Meta::NameValue(meta) = &attribute.meta else {
        return None;
    };
    let syn::Expr::Lit(expression) = &meta.value else {
        return None;
    };
    let syn::Lit::Str(text) = &expression.lit else {
        return None;
    };
    Some(text.value())
}

fn check_grouping_docs(
    attrs: &[syn::Attribute],
    suffix: &str,
    functions: bool,
) -> Result<bool, String> {
    let docs: Vec<_> = attrs.iter().filter_map(inner_doc).collect();
    let mut theme = None;
    let mut explanation = false;
    for line in docs.iter().flat_map(|doc| doc.lines()).map(str::trim) {
        if let Some(value) = line.strip_prefix("theme:") {
            if theme.is_some() || value.trim() != suffix {
                return Err(format!(
                    "Declare exactly one module doc field `theme: {suffix}`."
                ));
            }
            theme = Some(value);
        } else if line.starts_with("scope:") || line.starts_with("target:") {
            return Err("Module docs use the mod declaration for scope and the module name for a concrete target.".into());
        } else {
            explanation |= crate::general::type_intent_boundaries::has_intent_text(line);
        }
    }
    if !explanation {
        if functions {
            return Err(
                "Add inner module docs explaining why these functions belong together.".into(),
            );
        }
        if theme.is_some() {
            return Err(
                "Add inner module docs explaining why these impls belong to this theme.".into(),
            );
        }
    }
    Ok(theme.is_some())
}

fn declaration(item: &Item) -> Option<&syn::Ident> {
    match item {
        Item::Struct(item) => Some(&item.ident),
        Item::Enum(item) => Some(&item.ident),
        Item::Union(item) => Some(&item.ident),
        Item::Trait(item) => Some(&item.ident),
        Item::Type(item) => Some(&item.ident),
        Item::Fn(item) => Some(&item.sig.ident),
        _ => None,
    }
}

fn uri_path(uri: &str) -> Option<PathBuf> {
    let encoded = uri.strip_prefix("file://")?;
    if !encoded.starts_with('/') {
        return None;
    }
    let mut bytes = Vec::with_capacity(encoded.len());
    let mut input = encoded.as_bytes().iter().copied();
    while let Some(byte) = input.next() {
        if byte == b'%' {
            let high = char::from(input.next()?).to_digit(16)?;
            let low = char::from(input.next()?).to_digit(16)?;
            bytes.push((high * 16 + low) as u8);
        } else {
            bytes.push(byte);
        }
    }
    Some(PathBuf::from(String::from_utf8(bytes).ok()?))
}
