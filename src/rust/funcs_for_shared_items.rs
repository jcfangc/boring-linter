//! Check the placement of constants and error types with uses in multiple modules.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use proc_macro2::{LineColumn, Span};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::Visit;

use super::OwnerModuleFinding;
use super::funcs_for_analyzer::{Analyzer, Definition, file_uri, source_position};
use super::funcs_for_cargo_metadata::CargoDependency;

type Position = (u64, u64);

pub(super) struct ModuleRange<'a> {
    pub(super) path: &'a Path,
    pub(super) body: Option<Span>,
    pub(super) depth: usize,
    pub(super) root_child: bool,
    pub(super) name: &'a str,
}

#[derive(Default)]
struct SourceItems {
    constants: Vec<syn::Ident>,
    types: Vec<(syn::Ident, Vec<syn::Path>)>,
    manual_errors: Vec<(syn::Path, syn::Ident)>,
    renames: Vec<(Span, syn::Ident)>,
    identifiers: BTreeMap<String, Vec<Span>>,
    ignored_ranges: Vec<Span>,
    imports: Vec<syn::ItemUse>,
}

impl<'ast> Visit<'ast> for SourceItems {
    fn visit_item_const(&mut self, item: &'ast syn::ItemConst) {
        self.constants.push(item.ident.clone());
        syn::visit::visit_item_const(self, item);
    }

    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        self.types
            .push((item.ident.clone(), derive_paths(&item.attrs)));
    }

    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        self.types
            .push((item.ident.clone(), derive_paths(&item.attrs)));
    }

    fn visit_item_use(&mut self, item: &'ast syn::ItemUse) {
        self.ignored_ranges.push(item.span());
        self.imports.push(item.clone());
        syn::visit::visit_item_use(self, item);
    }

    fn visit_use_rename(&mut self, item: &'ast syn::UseRename) {
        self.renames.push((item.ident.span(), item.rename.clone()));
    }

    fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
        self.identifiers
            .entry(segment.ident.to_string())
            .or_default()
            .push(segment.ident.span());
        syn::visit::visit_path_segment(self, segment);
    }

    fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
        self.ignored_ranges.push(item.self_ty.span());
        if let Some((_, path, _)) = &item.trait_
            && let syn::Type::Path(target) =
                super::funcs_for_named_results::unparenthesized(&item.self_ty)
            && let Some(target) = target.path.segments.last()
        {
            self.manual_errors
                .push((path.clone(), target.ident.clone()));
        }
        syn::visit::visit_item_impl(self, item);
    }
}

fn derive_paths(attrs: &[syn::Attribute]) -> Vec<syn::Path> {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("derive"))
        .filter_map(|attr| {
            attr.parse_args_with(Punctuated::<syn::Path, syn::Token![,]>::parse_terminated)
                .ok()
        })
        .flatten()
        .collect()
}

struct SourceModules<'a> {
    path: &'a Path,
    contents: String,
    modules: Vec<(usize, ModuleRange<'a>)>,
    items: SourceItems,
}

impl SourceModules<'_> {
    fn module_at(&self, position: Position) -> Option<usize> {
        if self
            .items
            .ignored_ranges
            .iter()
            .any(|span| contains(&self.contents, *span, position))
        {
            return None;
        }
        self.owning_module_at(position)
    }

    fn owning_module_at(&self, position: Position) -> Option<usize> {
        let mut matches = self.modules.iter().filter(|(_, module)| {
            module
                .body
                .is_none_or(|span| contains(&self.contents, span, position))
        });
        let mut best = matches.next()?;
        let mut ambiguous = false;
        for current in matches {
            match current.1.depth.cmp(&best.1.depth) {
                std::cmp::Ordering::Greater => {
                    best = current;
                    ambiguous = false;
                }
                std::cmp::Ordering::Equal => ambiguous = true,
                std::cmp::Ordering::Less => {}
            }
        }
        (!ambiguous).then_some(best.0)
    }

    fn definition(&self, ident: &syn::Ident) -> Definition {
        let (line, character) = source_position(&self.contents, ident.span().start());
        Definition {
            uri: file_uri(self.path),
            line,
            character,
        }
    }

    fn resolve(
        &self,
        analyzer: &mut Analyzer,
        position: LineColumn,
        method: &str,
    ) -> io::Result<Vec<Definition>> {
        analyzer.definition(self.path, &self.contents, position, method)
    }
}

fn contains(source: &str, span: Span, position: Position) -> bool {
    source_position(source, span.start()) <= position
        && position < source_position(source, span.end())
}

pub(super) fn check_shared_items(
    root: &Path,
    entry: &Path,
    modules: Vec<ModuleRange<'_>>,
    dependencies: &[CargoDependency],
    selected: &[&Path],
    analyzer: &mut Analyzer,
    rules: &[u16],
) -> io::Result<Vec<OwnerModuleFinding>> {
    let mut files: BTreeMap<String, SourceModules<'_>> = BTreeMap::new();
    for (id, module) in modules.into_iter().enumerate() {
        let uri = file_uri(module.path);
        if !files.contains_key(&uri) {
            let contents = std::fs::read_to_string(module.path)?;
            let syntax = syn::parse_file(&contents).map_err(io::Error::other)?;
            let mut items = SourceItems::default();
            items.visit_file(&syntax);
            files.insert(
                uri.clone(),
                SourceModules {
                    path: module.path,
                    contents,
                    modules: Vec::new(),
                    items,
                },
            );
        }
        files.get_mut(&uri).unwrap().modules.push((id, module));
    }

    let errors = rules.iter().any(|number| matches!(number, 47 | 48));
    let thiserror: Vec<_> = dependencies
        .iter()
        .filter(|dep| dep.name == "thiserror")
        .collect();
    let manual_errors = if errors {
        manual_error_definitions(&files, analyzer)?
    } else {
        BTreeSet::new()
    };
    let mut findings = Vec::new();
    for file in files.values() {
        let Ok(path) = file.path.strip_prefix(root) else {
            continue;
        };
        if !selected.contains(&path) {
            continue;
        }
        if rules.contains(&46) {
            for ident in &file.items.constants {
                if let Some((definition, module, count)) =
                    shared_definition(&files, file, ident, analyzer)?
                    && !(module.root_child
                        && module.name == "consts"
                        && module.path == entry.with_file_name("consts.rs"))
                {
                    findings.push(OwnerModuleFinding {
                        rule: "RUST_SHARED_CONST_LOCATION",
                        path: path.to_owned(),
                        line: definition.line as usize + 1,
                        cause: format!("Constant {ident} is used by {count} modules. Its shared owner is the entry-level consts.rs."),
                    });
                }
            }
        }
        if !errors {
            continue;
        }
        for (ident, derives) in &file.items.types {
            let derived = derives_thiserror(file, derives, &thiserror, analyzer)?;
            if !derived && !manual_errors.contains(&file.definition(ident)) {
                continue;
            }
            let Some((definition, module, count)) =
                shared_definition(&files, file, ident, analyzer)?
            else {
                continue;
            };
            if rules.contains(&47)
                && !(module.root_child
                    && module.name == "errors"
                    && module.path == entry.with_file_name("errors.rs"))
            {
                findings.push(OwnerModuleFinding {
                    rule: "RUST_SHARED_ERROR_LOCATION",
                    path: path.to_owned(),
                    line: definition.line as usize + 1,
                    cause: format!("Error type {ident} is used by {count} modules. Its shared owner is the entry-level errors.rs."),
                });
            }
            if rules.contains(&48) && !derived {
                let dependency = if thiserror.is_empty() {
                    "Cargo metadata also has no thiserror dependency."
                } else {
                    "Cargo metadata declares thiserror."
                };
                findings.push(OwnerModuleFinding {
                    rule: "RUST_SHARED_ERROR_THISERROR",
                    path: path.to_owned(),
                    line: definition.line as usize + 1,
                    cause: format!("Shared error type {ident} has no resolved thiserror::Error derive. {dependency}"),
                });
            }
        }
    }
    Ok(findings)
}

fn shared_definition<'a>(
    files: &'a BTreeMap<String, SourceModules<'_>>,
    file: &'a SourceModules<'_>,
    ident: &syn::Ident,
    analyzer: &mut Analyzer,
) -> io::Result<Option<(Definition, &'a ModuleRange<'a>, usize)>> {
    let definition = file.definition(ident);
    let Some(owner) = file.module_at((definition.line, definition.character)) else {
        return Ok(None);
    };
    let mut users = BTreeSet::new();
    let references = analyzer.references(&definition)?;
    for location in references {
        let Some(source) = files.get(&location.uri) else {
            continue;
        };
        let position = (location.line, location.character);
        if let Some(module) = source.module_at(position) {
            users.insert(module);
        } else {
            users.extend(alias_users(files, source, position, &definition, analyzer)?);
        }
    }
    Ok((users.len() >= 2).then(|| {
        let module = &file.modules.iter().find(|(id, _)| *id == owner).unwrap().1;
        (definition, module, users.len())
    }))
}

fn alias_users(
    files: &BTreeMap<String, SourceModules<'_>>,
    file: &SourceModules<'_>,
    position: Position,
    definition: &Definition,
    analyzer: &mut Analyzer,
) -> io::Result<BTreeSet<usize>> {
    let mut users = BTreeSet::new();
    for (original, rename) in &file.items.renames {
        if !contains(&file.contents, *original, position) {
            continue;
        }
        let alias = file.definition(rename);
        let name = rename.to_string();
        for (file, span) in files.values().flat_map(|source| {
            source
                .items
                .identifiers
                .get(&name)
                .into_iter()
                .flatten()
                .map(move |span| (source, span))
        }) {
            let Some(module) = file.module_at(source_position(&file.contents, span.start())) else {
                continue;
            };
            let definitions = file.resolve(analyzer, span.start(), "textDocument/definition")?;
            if definitions
                .iter()
                .any(|resolved| resolved == definition || resolved == &alias)
            {
                users.insert(module);
            }
        }
    }
    Ok(users)
}

fn standard_error_source(definition: &Definition) -> bool {
    definition.uri.ends_with("/library/core/src/error.rs")
        || definition.uri.ends_with("/library/std/src/error.rs")
}

// Keep the module token so the analyzer can distinguish a local error module.
fn error_import<'a>(
    tree: &'a syn::UseTree,
    alias: &syn::Ident,
    parent: Option<&'a syn::Ident>,
) -> Option<&'a syn::Ident> {
    match tree {
        syn::UseTree::Path(path) => error_import(&path.tree, alias, Some(&path.ident)),
        syn::UseTree::Group(group) => group
            .items
            .iter()
            .find_map(|child| error_import(child, alias, parent)),
        syn::UseTree::Name(item) if item.ident == "Error" && alias == "Error" => parent,
        syn::UseTree::Rename(item) if item.ident == "Error" && item.rename == *alias => parent,
        _ => None,
    }
}

// Offline Cargo metadata can omit the edge from std::error::Error to core.
// If the trait lookup failed, require evidence for its containing module.
fn unresolved_error_path(
    file: &SourceModules<'_>,
    path: &syn::Path,
    analyzer: &mut Analyzer,
) -> io::Result<bool> {
    let mut segments = path.segments.iter().rev();
    let Some(name) = segments.next().map(|segment| &segment.ident) else {
        return Ok(false);
    };
    let module = if let Some(parent) = segments.next() {
        if name != "Error" || parent.ident != "error" {
            return Ok(false);
        }
        if path.leading_colon.is_some()
            && path.segments.len() == 3
            && segments
                .next()
                .is_some_and(|root| root.ident == "std" || root.ident == "core")
        {
            return Ok(true);
        }
        &parent.ident
    } else {
        let owner = file.owning_module_at(source_position(&file.contents, name.span().start()));
        let Some(parent) = file.items.imports.iter().find_map(|import| {
            let position = source_position(&file.contents, import.span().start());
            if owner.is_some() && owner == file.owning_module_at(position) {
                return error_import(&import.tree, name, None);
            }
            None
        }) else {
            return Ok(false);
        };
        parent
    };
    let definitions = file.resolve(analyzer, module.span().start(), "textDocument/definition")?;
    Ok(definitions.iter().any(standard_error_source))
}

fn manual_error_definitions(
    files: &BTreeMap<String, SourceModules<'_>>,
    analyzer: &mut Analyzer,
) -> io::Result<BTreeSet<Definition>> {
    let mut errors = BTreeSet::new();
    let renamed: BTreeSet<_> = files
        .values()
        .flat_map(|file| &file.items.renames)
        .map(|(_, alias)| alias.to_string())
        .collect();
    for file in files.values() {
        for (path, self_type) in &file.items.manual_errors {
            let Some(trait_name) = path.segments.last().map(|segment| &segment.ident) else {
                continue;
            };
            let spelling = trait_name.to_string();
            if !spelling.ends_with("Error") && !renamed.contains(&spelling) {
                continue;
            }
            let definitions = file.resolve(
                analyzer,
                trait_name.span().start(),
                "textDocument/definition",
            )?;
            if definitions.iter().any(standard_error_source)
                || (definitions.is_empty() && unresolved_error_path(file, path, analyzer)?)
            {
                let mut definitions = file.resolve(
                    analyzer,
                    self_type.span().start(),
                    "textDocument/typeDefinition",
                )?;
                if definitions.is_empty() {
                    definitions = file.resolve(
                        analyzer,
                        self_type.span().start(),
                        "textDocument/definition",
                    )?;
                }
                errors.extend(definitions);
            }
        }
    }
    Ok(errors)
}

fn derives_thiserror(
    file: &SourceModules<'_>,
    derives: &[syn::Path],
    dependencies: &[&CargoDependency],
    analyzer: &mut Analyzer,
) -> io::Result<bool> {
    if dependencies.is_empty() {
        return Ok(false);
    }
    let aliases: BTreeSet<_> = dependencies
        .iter()
        .map(|dep| dep.rename.as_deref().unwrap_or(&dep.name).replace('-', "_"))
        .collect();
    for derive in derives {
        let segments: Vec<_> = derive
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect();
        let Some(ident) = derive.segments.last().map(|segment| &segment.ident) else {
            continue;
        };
        match segments.as_slice() {
            [name, item] if item == "Error" && aliases.contains(name) => return Ok(true),
            [alias] => {
                let position = source_position(&file.contents, ident.span().start());
                let module = file.owning_module_at(position);
                if file.items.imports.iter().any(|import| {
                    module.is_some()
                        && file.owning_module_at(source_position(
                            &file.contents,
                            import.span().start(),
                        )) == module
                        && imports_thiserror(&import.tree, alias, &aliases, false)
                }) {
                    return Ok(true);
                }
            }
            _ => {}
        }
        // A qualified re-export may be resolvable without a local direct import.
        if !ident.to_string().ends_with("Error") {
            continue;
        }
        let definitions =
            file.resolve(analyzer, ident.span().start(), "textDocument/definition")?;
        if definitions.iter().any(|definition| {
            definition.uri.contains("/registry/src/") && definition.uri.contains("/thiserror-impl-")
                || dependencies
                    .iter()
                    .filter_map(|dep| dep.path.as_deref())
                    .any(|path| definition.uri.starts_with(&format!("{}/", file_uri(path))))
        }) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn imports_thiserror(
    tree: &syn::UseTree,
    alias: &str,
    packages: &BTreeSet<String>,
    inside_package: bool,
) -> bool {
    match tree {
        syn::UseTree::Path(path)
            if !inside_package && packages.contains(&path.ident.to_string()) =>
        {
            imports_thiserror(&path.tree, alias, packages, true)
        }
        syn::UseTree::Group(group) => group
            .items
            .iter()
            .any(|tree| imports_thiserror(tree, alias, packages, inside_package)),
        syn::UseTree::Name(name) => inside_package && name.ident == "Error" && alias == "Error",
        syn::UseTree::Rename(rename) => {
            inside_package && rename.ident == "Error" && rename.rename == alias
        }
        _ => false,
    }
}
