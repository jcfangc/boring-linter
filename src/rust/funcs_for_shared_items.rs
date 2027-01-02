// boring:reason[110] Imports, aliases and reexports all affect the same item identity before counting cross-module uses.
//! theme: shared_items
//! Count distinct users of constants and error types and check their shared owner.

use std::collections::{BTreeMap, BTreeSet, btree_map::Entry};
use std::io;
use std::path::Path;

use proc_macro2::{LineColumn, Span};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::Visit;

use super::OwnerModuleFinding;
use super::funcs_for_analyzer::{Analyzer, Definition, Position, file_uri, source_position};
use super::funcs_for_cargo_metadata::CargoDependency;

const DERIVE: &str = "derive";
const CONSTANT_RULE: u16 = 46;
const ERROR_RULE: u16 = 47;
const DERIVE_RULE: u16 = 48;
const CONSTANT_LOCATION: &str = "RUST_SHARED_CONST_LOCATION";
const ERROR_LOCATION: &str = "RUST_SHARED_ERROR_LOCATION";
const ERROR_DERIVE: &str = "RUST_SHARED_ERROR_THISERROR";
const CONSTANTS: &str = "consts";
const ERRORS: &str = "errors";
const MIN_USERS: usize = 2;
const FIRST_LINE: usize = 1;
const THISERROR: &str = "thiserror";
const HAS_DEPENDENCY: &str = "Cargo metadata declares thiserror.";
const NO_DEPENDENCY: &str = "Cargo metadata also has no thiserror dependency.";
const DEFINITION: &str = "textDocument/definition";
const TYPE_DEFINITION: &str = "textDocument/typeDefinition";
const NONEMPTY_TRAIT: &str = "candidate filter requires a nonempty trait path";
const ERROR: &str = "Error";
const ERROR_MODULE: &str = "error";
const STD: &str = "std";
const CORE: &str = "core";
const STANDARD_ERROR_PATH_LEN: usize = 3;
const CORE_SOURCE: &str = "/library/core/src/error.rs";
const STD_SOURCE: &str = "/library/std/src/error.rs";
const REGISTRY: &str = "/registry/src/";
const DERIVE_PACKAGE: &str = "/thiserror-impl-";
const CRATE_DASH: char = '-';
const CRATE_SEPARATOR: &str = "_";

// A source file can contain multiple inline modules, each with a crate-wide ID.
pub(super) struct ModuleRange<'a> {
    pub(super) id: usize,
    pub(super) path: &'a Path,
    pub(super) body: Option<Span>,
    pub(super) depth: usize,
    pub(super) root_child: bool,
    pub(super) name: &'a str,
}

// A derive can identify an error type even without a visible trait implementation.
struct TypeDeclaration {
    ident: syn::Ident,
    derives: Vec<syn::Path>,
}

// An impl is a candidate until the analyzer confirms the standard trait.
struct TraitImpl {
    path: syn::Path,
    target: syn::Ident,
}

// A renamed import connects a use of the original token to a new local name.
struct Rename {
    original: Span,
    alias: syn::Ident,
}

// Index the file once for both rule families. Keep spans for semantic lookups.
#[derive(Default)]
struct SourceItems {
    constants: Vec<syn::Ident>,
    types: Vec<TypeDeclaration>,
    manual_errors: Vec<TraitImpl>,
    renames: Vec<Rename>,
    identifiers: BTreeMap<String, Vec<Span>>,
    ignored_ranges: Vec<Span>,
    imports: Vec<syn::ItemUse>,
}

impl<'ast> Visit<'ast> for SourceItems {
    fn visit_item(&mut self, item: &'ast syn::Item) {
        // Record declarations before walking executable bodies and nested modules.
        match item {
            // Constant initializers may themselves reference shared items.
            syn::Item::Const(item) => self.constants.push(item.ident.clone()),
            // Keep only the struct's own derive paths as evidence for its definition.
            syn::Item::Struct(item) => {
                // Fields cannot contribute derive attributes to the enclosing type.
                self.types.push(TypeDeclaration {
                    ident: item.ident.clone(),
                    derives: derive_paths(&item.attrs),
                });
            }
            // Enum variants belong to one error declaration.
            syn::Item::Enum(item) => {
                // A single enum derive covers all variants.
                self.types.push(TypeDeclaration {
                    ident: item.ident.clone(),
                    derives: derive_paths(&item.attrs),
                });
            }
            // A use statement introduces a binding without establishing an actual user.
            syn::Item::Use(item) => {
                // Keep the import tree so grouped and renamed derives can be resolved later.
                self.ignored_ranges.push(item.span());
                self.imports.push(item.clone());
            }
            // The impl target identifies the owner, not another consumer.
            syn::Item::Impl(item) => {
                // Walk method bodies but exclude the self type from reference counts.
                self.ignored_ranges.push(item.self_ty.span());
                let target = super::funcs_for_named_results::unparenthesized(&item.self_ty);
                // Only trait implementations on named types can be resolved to an error.
                if let Some(contract) = &item.trait_
                    && let syn::Type::Path(syn::TypePath { path, .. }) = target
                    && let Some(last) = path.segments.last()
                {
                    // syn places the trait path between the optional negation and for token.
                    self.manual_errors.push(TraitImpl {
                        path: contract.1.clone(),
                        target: last.ident.clone(),
                    });
                }
            }
            // Other declarations still contribute nested paths through the default visitor.
            _ => {}
        }
        syn::visit::visit_item(self, item);
    }

    fn visit_use_rename(&mut self, item: &'ast syn::UseRename) {
        self.renames.push(Rename {
            original: item.ident.span(),
            alias: item.rename.clone(),
        });
    }

    fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
        self.identifiers
            .entry(segment.ident.to_string())
            .or_default()
            .push(segment.ident.span());
        syn::visit::visit_path_segment(self, segment);
    }
}

fn derive_paths(attrs: &[syn::Attribute]) -> Vec<syn::Path> {
    // boring:reason[24] Preserve each derive path of this declaration after the file AST is released.
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident(DERIVE))
        .filter_map(|attr| {
            // Parse comma-separated paths independently for each stacked attribute.
            attr.parse_args_with(Punctuated::<syn::Path, syn::Token![,]>::parse_terminated)
                .ok()
        })
        .flatten()
        .collect()
}

// Keep syntax and source coordinates aligned across inline modules of the same file.
struct SourceModules<'a> {
    path: &'a Path,
    contents: String,
    modules: Vec<ModuleRange<'a>>,
    items: SourceItems,
}

type Files<'a> = BTreeMap<String, SourceModules<'a>>;

impl SourceModules<'_> {
    // boring:reason[50] Position is a Copy pair of LSP coordinates.
    fn module_at(&self, position: Position) -> Option<&ModuleRange<'_>> {
        let items = &self.items;
        // Import statements and impl headers do not count as consumers.
        if items
            .ignored_ranges
            .iter()
            .any(|span| contains(&self.contents, *span, position))
        {
            // An alias at this position needs its own resolution pass.
            return None;
        }
        self.owning_module_at(position)
    }

    // boring:reason[50] Position is Copy and compared against every enclosing range.
    fn owning_module_at(&self, position: Position) -> Option<&ModuleRange<'_>> {
        let mut candidates = self.modules.iter().filter(|module| {
            // File modules enclose the whole document. Inline modules only own their body.
            module
                .body
                .is_none_or(|span| contains(&self.contents, span, position))
        });
        let mut best = candidates.next()?;
        let mut ambiguous = false;
        // Resolve depth ties in one pass without sorting overlapping ranges.
        for current in candidates {
            // boring:reason[25] Equal deepest ranges make the owner ambiguous until a deeper range supersedes them.
            match current.depth.cmp(&best.depth) {
                // A deeper owner supersedes every enclosing tie.
                std::cmp::Ordering::Greater => {
                    // Reset ambiguity when narrowing the candidate range.
                    best = current;
                    ambiguous = false;
                }
                // Neither declaration is more specific.
                std::cmp::Ordering::Equal => ambiguous = true,
                // An enclosing module cannot displace a nested one.
                std::cmp::Ordering::Less => {}
            }
        }
        (!ambiguous).then_some(best)
        // boring:reason[51] Retain only the deepest candidate and its tie status until the last range.
    }

    fn definition(&self, ident: &syn::Ident) -> Definition {
        Definition {
            uri: file_uri(self.path),
            position: source_position(&self.contents, ident.span().start()),
        }
    }

    fn resolve(
        &self,
        analyzer: &mut Analyzer,
        // boring:reason[50] LineColumn is a Copy token position passed directly to the LSP client.
        position: LineColumn,
        method: &str,
    ) -> io::Result<Vec<Definition>> {
        analyzer.definition(self.path, &self.contents, position, method)
    }
}

// boring:reason[50] Both Span and Position implement Copy.
fn contains(source: &str, span: Span, position: Position) -> bool {
    source_position(source, span.start()) <= position
        && position < source_position(source, span.end())
}

fn index_modules<'a>(
    // boring:reason[50] Consume the crate's ranges once and move them into their document groups.
    modules: impl Iterator<Item = ModuleRange<'a>>,
) -> io::Result<Files<'a>> {
    // boring:reason[24] Cross-file reference lookups need one parsed document per URI in this target.
    let mut files = BTreeMap::new();
    // Parse only the first time a document is encountered.
    for module in modules {
        // boring:reason[25] The entry determines whether inline modules can reuse an existing parse.
        let source = match files.entry(file_uri(module.path)) {
            // Several logical modules may share a physical document.
            Entry::Occupied(entry) => entry.into_mut(),
            // Keep the owned source text for UTF-16 position conversion.
            Entry::Vacant(entry) => {
                // Load the file once and discard its full syntax tree after collecting facts.
                let contents = std::fs::read_to_string(module.path)?;
                let syntax = syn::parse_file(&contents).map_err(io::Error::other)?;
                let mut items = SourceItems::default();
                items.visit_file(&syntax);
                entry.insert(SourceModules {
                    path: module.path,
                    contents,
                    // boring:reason[24] Keep all inline ranges of this document to select the deepest matching owner.
                    modules: Vec::new(),
                    items,
                })
            } // boring:reason[51] Mutation ends after the visitor has scanned this one syntax tree.
        };
        source.modules.push(module);
    }
    Ok(files)
    // boring:reason[51] Group all modules before resolving references, which may point to a later document.
}

// One decision about sharing may justify both a placement and a derive diagnostic.
struct Sharing<'a> {
    owner: &'a ModuleRange<'a>,
    line: usize,
    count: usize,
}

impl Sharing<'_> {
    fn belongs_to(&self, entry: &Path, name: &str) -> bool {
        let owner = self.owner;
        owner.root_child
            && owner.name == name
            && owner.path == entry.with_file_name(format!("{name}.rs"))
    }
}

pub(super) fn check_shared_items<'a>(
    root: &Path,
    entry: &Path,
    // boring:reason[50] The range iterator transfers each module to the target index without a second buffer.
    modules: impl Iterator<Item = ModuleRange<'a>>,
    dependencies: &[CargoDependency],
    selected: &[&Path],
    analyzer: &mut Analyzer,
    rules: &[u16],
) -> io::Result<Vec<OwnerModuleFinding>> {
    let files = index_modules(modules)?;
    let errors = rules.contains(&ERROR_RULE) || rules.contains(&DERIVE_RULE);
    let thiserror = Thiserror::discover(dependencies);
    // Constant placement alone does not need trait or type resolution.
    let manual = errors
        .then(|| manual_error_definitions(&files, analyzer))
        .transpose()?;
    // boring:reason[24] The caller merges and sorts at most one placement and one derive finding per declaration.
    let mut findings = Vec::new();
    // Inspect selected owners against the complete target index.
    for file in files.values() {
        // boring:reason[25] Files outside the project cannot have a repository-relative diagnostic.
        let Ok(path) = file.path.strip_prefix(root) else {
            // Keep external references out of the report.
            continue;
        };
        // boring:reason[25] Unselected modules are still potential users of a selected symbol.
        if !selected.contains(&path) {
            // Only the declaration file determines diagnostic selection.
            continue;
        }
        let items = &file.items;
        // Skip constant lookups entirely when only error policies are selected.
        let constants = items
            .constants
            .iter()
            .filter(|_| rules.contains(&CONSTANT_RULE));
        // Reference counts are per symbol, including constants with identical names.
        for ident in constants {
            // boring:reason[25] A placement warning requires both shared use and a noncanonical owner.
            if let Some(shared) = shared_definition(&files, file, ident, analyzer)?
                && !shared.belongs_to(entry, CONSTANTS)
            {
                // Keep the original declaration as the repair site.
                let count = shared.count;
                findings.push(OwnerModuleFinding {
                    rule: CONSTANT_LOCATION, path:path.to_owned(), line:shared.line,
                    cause: format!("Constant {ident} is used by {count} modules. Its shared owner is the entry-level consts.rs."),
                });
            }
        }
        // boring:reason[25] Without error rules there is no manual implementation index to consult.
        let Some(manual) = &manual else {
            // Continue with the next document's constants.
            continue;
        };
        // Derived and manual implementations can have independent placement issues.
        for declaration in &items.types {
            // Resolve derives before checking the manual implementation index.
            let ident = &declaration.ident;
            let derived = derives_thiserror(file, &declaration.derives, &thiserror, analyzer)?;
            // boring:reason[25] Ordinary types have no error ownership obligations.
            if !derived && !manual.contains(&file.definition(ident)) {
                // Avoid reference queries for unrelated declarations.
                continue;
            }
            // boring:reason[25] Local error types remain with their sole consumer.
            let Some(shared) = shared_definition(&files, file, ident, analyzer)? else {
                // A single module cannot establish shared ownership.
                continue;
            };
            // boring:reason[25] Enforce placement only when this specific rule is enabled.
            if rules.contains(&ERROR_RULE) && !shared.belongs_to(entry, ERRORS) {
                // The usage count explains why the type needs a common home.
                let count = shared.count;
                findings.push(OwnerModuleFinding {
                    rule: ERROR_LOCATION, path:path.to_owned(), line:shared.line,
                    cause:format!("Error type {ident} is used by {count} modules. Its shared owner is the entry-level errors.rs."),
                });
            }
            // boring:reason[25] A manual impl can be correctly located but still lack the required derive.
            if rules.contains(&DERIVE_RULE) && !derived {
                // boring:reason[25] Dependency absence calls for a manifest change in addition to a derive.
                let dependency = if thiserror.aliases.is_empty() {
                    // No direct dependency is available to import.
                    NO_DEPENDENCY
                } else {
                    // The declared dependency alone does not prove usage.
                    HAS_DEPENDENCY
                };
                findings.push(OwnerModuleFinding {
                    rule: ERROR_DERIVE, path:path.to_owned(), line:shared.line,
                    cause:format!("Shared error type {ident} has no resolved thiserror::Error derive. {dependency}"),
                });
            }
        }
    }
    Ok(findings)
    // boring:reason[51] Accumulate the selected declarations' findings in one target buffer before returning them for sorting.
}

fn shared_definition<'a>(
    files: &'a Files<'_>,
    file: &'a SourceModules<'_>,
    ident: &syn::Ident,
    analyzer: &mut Analyzer,
) -> io::Result<Option<Sharing<'a>>> {
    let definition = file.definition(ident);
    let position = definition.position;
    // Multiple declarations may include the same physical file.
    let Some(owner) = file.module_at(position) else {
        // An ambiguous owner cannot support a placement recommendation.
        return Ok(None);
    };
    // boring:reason[24] Deduplicate users by module ID across references and aliases, bounded by this target's module count.
    let mut users = BTreeSet::new();
    // Ignore references in dependencies outside the target index.
    for location in analyzer.references(&definition)? {
        // boring:reason[25] Only local modules participate in this crate's ownership count.
        let Some(source) = files.get(&location.uri) else {
            // Workspace references may originate in a different crate.
            continue;
        };
        // boring:reason[25] A renamed import is a link to resolve rather than a consumer.
        if let Some(module) = source.module_at(location.position) {
            // Several uses in the same module still count once.
            users.insert(module.id);
        } else {
            // Resolve uses of the local spelling before counting consumers.
            alias_users(
                files,
                source,
                location.position,
                &definition,
                analyzer,
                &mut users,
            )?;
        }
    }
    Ok((users.len() >= MIN_USERS).then_some(Sharing {
        owner,
        line: position.line as usize + FIRST_LINE,
        count: users.len(),
    }))
    // boring:reason[51] Direct references and aliases must share the same deduplication set until the last reference.
}

fn alias_users(
    files: &Files<'_>,
    file: &SourceModules<'_>,
    // boring:reason[50] Position is Copy and describes the source token of the renamed import.
    position: Position,
    definition: &Definition,
    analyzer: &mut Analyzer,
    users: &mut BTreeSet<usize>,
) -> io::Result<()> {
    let items = &file.items;
    let renames = items
        .renames
        .iter()
        .filter(|rename| contains(&file.contents, rename.original, position));
    // Search only the aliases introduced by this particular use statement.
    for rename in renames {
        // The resolver may return the alias declaration or its original target.
        let alias = file.definition(&rename.alias);
        let name = rename.alias.to_string();
        // Public aliases may be consumed by another document in this target.
        for source in files.values() {
            // Index paths by spelling before making semantic queries.
            let items = &source.items;
            let spans = items.identifiers.get(&name).into_iter().flatten();
            // Check each occurrence because shadowing varies across scopes.
            for span in spans {
                // boring:reason[25] Only unambiguous executable or type references count as users.
                let Some(module) =
                    source.module_at(source_position(&source.contents, span.start()))
                else {
                    // Do not count imports or impl targets as consumers.
                    continue;
                };
                let definitions = source.resolve(analyzer, span.start(), DEFINITION)?;
                // boring:reason[25] A matching name alone cannot disambiguate shadowed aliases.
                if definitions
                    .iter()
                    .any(|resolved| resolved == definition || resolved == &alias)
                {
                    // The caller owns the set shared with direct uses.
                    users.insert(module.id);
                }
            }
        }
    }
    Ok(())
}

fn standard_error_source(definition: &Definition) -> bool {
    definition.uri.ends_with(CORE_SOURCE) || definition.uri.ends_with(STD_SOURCE)
}

fn error_import<'a>(
    tree: &'a syn::UseTree,
    alias: &syn::Ident,
    // boring:reason[50] The optional parent reference is Copy and remains tied to this import tree.
    parent: Option<&'a syn::Ident>,
) -> Option<&'a syn::Ident> {
    // Preserve the module token so the analyzer can exclude local error modules.
    match tree {
        // Descend one segment and retain its name as the nearest parent.
        syn::UseTree::Path(path) => error_import(&path.tree, alias, Some(&path.ident)),
        // Each member inherits the parent outside the braces.
        syn::UseTree::Group(group) => group
            .items
            .iter()
            .find_map(|child| error_import(child, alias, parent)),
        // A direct import preserves the Error spelling.
        syn::UseTree::Name(item) => parent.filter(|_| item.ident == ERROR && alias == ERROR),
        // An explicit rename only binds the local spelling.
        syn::UseTree::Rename(item) => {
            // Keep the original parent span for semantic resolution.
            parent.filter(|_| item.ident == ERROR && item.rename == *alias)
        }
        // A wildcard does not explicitly bind the requested token.
        syn::UseTree::Glob(_) => None,
    }
}

impl SourceModules<'_> {
    fn imports_at(&self, token: &syn::Ident) -> impl Iterator<Item = &syn::ItemUse> {
        let owner = self.owning_module_at(source_position(&self.contents, token.span().start()));
        let items = &self.items;
        items.imports.iter().filter(move |import| {
            // Equal spellings in a sibling module have independent import scopes.
            let position = source_position(&self.contents, import.span().start());
            owner
                .zip(self.owning_module_at(position))
                .is_some_and(|pair| std::ptr::eq(pair.0, pair.1))
        })
    }
}

// Offline metadata can omit the edge from std::error::Error to core.
// If trait lookup failed, require evidence for its containing module.
fn unresolved_error_path(
    file: &SourceModules<'_>,
    path: &syn::Path,
    analyzer: &mut Analyzer,
) -> io::Result<bool> {
    let mut segments = path.segments.iter().rev();
    // Incomplete syntax cannot establish trait identity.
    let Some(name) = segments.next().map(|segment| &segment.ident) else {
        // Do not issue a query without a source token.
        return Ok(false);
    };
    // Qualified names provide the module directly. Bare names need a matching import.
    let module = if let Some(parent) = segments.next() {
        // Only the standard trait's suffix is eligible for this fallback.
        if name != ERROR || parent.ident != ERROR_MODULE {
            // Local traits with similar spellings are insufficient.
            return Ok(false);
        }
        // A fully qualified absolute standard path is unambiguous without another round trip.
        if path.leading_colon.is_some()
            && path.segments.len() == STANDARD_ERROR_PATH_LEN
            && segments
                .next()
                .is_some_and(|root| root.ident == STD || root.ident == CORE)
        {
            // Accept the absolute path even without installed library sources.
            return Ok(true);
        }
        &parent.ident
    } else {
        // Walk only imports from the impl's own module.
        let Some(parent) = file
            .imports_at(name)
            .find_map(|import| error_import(&import.tree, name, None))
        else {
            // The bare spelling alone is not a standard library reference.
            return Ok(false);
        };
        parent
    };
    let definitions = file.resolve(analyzer, module.span().start(), DEFINITION)?;
    Ok(definitions.iter().any(standard_error_source))
    // boring:reason[51] Consume the name, parent and optional absolute root from a single reverse traversal.
}

fn manual_error_definitions(
    files: &Files<'_>,
    analyzer: &mut Analyzer,
) -> io::Result<BTreeSet<Definition>> {
    // boring:reason[24] Cross-file impls may name an imported alias. Index one spelling per distinct rename in this target.
    let renamed: BTreeSet<_> = files
        .values()
        .flat_map(|file| {
            // Re-exports can introduce trait spellings in another file.
            let items = &file.items;
            items.renames.iter().map(|rename| rename.alias.to_string())
        })
        .collect();
    // boring:reason[24] Reuse the resolved type set for all selected declarations, bounded by the target's impls.
    let mut errors = BTreeSet::new();
    // An impl may live in a different module from its target.
    for file in files.values() {
        // Check only trait impls with a named self type.
        let items = &file.items;
        let candidates = items.manual_errors.iter().filter(|candidate| {
            // Skip unrelated traits before querying the server.
            let path = &candidate.path;
            path.segments.last().is_some_and(|segment| {
                // Include nonstandard spellings only when an alias can explain them.
                let spelling = segment.ident.to_string();
                spelling.ends_with(ERROR) || renamed.contains(&spelling)
            })
        });
        // Confirm trait identity before resolving the self type.
        for candidate in candidates {
            // The candidate filter verified a final trait segment.
            let path = &candidate.path;
            let trait_name = &path.segments.last().expect(NONEMPTY_TRAIT).ident;
            let definitions = file.resolve(analyzer, trait_name.span().start(), DEFINITION)?;
            // boring:reason[25] A resolved local trait must never trigger the offline standard-library fallback.
            if definitions.iter().any(standard_error_source)
                || (definitions.is_empty() && unresolved_error_path(file, path, analyzer)?)
            {
                // Resolve aliases to their underlying type when possible.
                let position = candidate.target.span().start();
                let resolved = file.resolve(analyzer, position, TYPE_DEFINITION)?;
                // boring:reason[25] Some named targets expose only a direct definition.
                if resolved.is_empty() {
                    // Keep all candidates returned for this target position.
                    errors.extend(file.resolve(analyzer, position, DEFINITION)?);
                } else {
                    // Prefer semantic type resolution over the alias declaration.
                    errors.extend(resolved);
                }
            }
        }
    }
    Ok(errors)
    // boring:reason[51] Each confirmed impl contributes definitions until every source in this target has been inspected.
}

// Cargo may expose thiserror through multiple renamed dependencies or local paths.
struct Thiserror {
    aliases: BTreeSet<String>,
    local_roots: Vec<String>,
}

impl Thiserror {
    fn discover(dependencies: &[CargoDependency]) -> Self {
        let declared = dependencies.iter().filter(|dep| dep.name == THISERROR);
        // boring:reason[24] Reuse the set of crate spellings across all derive checks in this Cargo target.
        let aliases = declared
            .clone()
            .map(|dep| {
                // Cargo converts dependency dashes to Rust identifier underscores.
                dep.rename
                    .as_deref()
                    .unwrap_or(&dep.name)
                    .replace(CRATE_DASH, CRATE_SEPARATOR)
            })
            .collect();
        // boring:reason[24] Cache one encoded URI prefix per direct path dependency for repeated resolution checks.
        let local_roots = declared
            .filter_map(|dep| dep.path.as_deref())
            .map(|path| format!("{}/", file_uri(path)))
            .collect();
        Self {
            aliases,
            local_roots,
        }
    }
}

fn derives_thiserror(
    file: &SourceModules<'_>,
    derives: &[syn::Path],
    package: &Thiserror,
    analyzer: &mut Analyzer,
) -> io::Result<bool> {
    let aliases = &package.aliases;
    // A local derive called Error does not establish the thiserror dependency.
    if aliases.is_empty() {
        // No supported package spelling is available.
        return Ok(false);
    }
    // Inspect each derive until one resolves to the expected implementation.
    for derive in derives {
        // Examine the path from its leaf without materializing all segment strings.
        let mut segments = derive.segments.iter().rev();
        // boring:reason[25] An incomplete path supplies no token for a semantic query.
        let Some(leaf) = segments.next() else {
            // Other attributes may still supply the expected derive.
            continue;
        };
        let ident = &leaf.ident;
        // boring:reason[25] Qualified paths use the Cargo alias while bare names depend on the local imports.
        if let Some(parent) = segments.next() {
            // boring:reason[25] Only an exact two-part path can be confirmed from Cargo metadata.
            if ident == ERROR
                && segments.next().is_none()
                && aliases.contains(&parent.ident.to_string())
            {
                // A directly declared crate exports the derive under its canonical name.
                return Ok(true);
            }
        } else {
            // A short path has no explicit package segment.
            // boring:reason[25] Bare derives must match an import in this module.
            if file
                .imports_at(ident)
                .any(|import| imports_thiserror(&import.tree, ident, aliases, false))
            {
                // An explicit import may rename the derive in this module.
                return Ok(true);
            }
        }
        // boring:reason[25] Only unresolved error-like names warrant a semantic re-export query.
        if !ident.to_string().ends_with(ERROR) {
            // Avoid resolving unrelated derives such as Clone or Debug.
            continue;
        }
        let definitions = file.resolve(analyzer, ident.span().start(), DEFINITION)?;
        // boring:reason[25] A re-export must lead back to the registry implementation or a declared local crate.
        if definitions.iter().any(|definition| {
            // A trailing slash on each root prevents sibling path prefix matches.
            let uri = &definition.uri;
            uri.contains(REGISTRY) && uri.contains(DERIVE_PACKAGE)
                || package.local_roots.iter().any(|root| uri.starts_with(root))
        }) {
            // One resolved derive suffices even with several unrelated attributes.
            return Ok(true);
        }
    } // boring:reason[51] Consume only this derive's path segments before inspecting the next attribute.
    Ok(false)
}

fn imports_thiserror(
    tree: &syn::UseTree,
    alias: &syn::Ident,
    packages: &BTreeSet<String>,
    inside_package: bool,
) -> bool {
    // Follow explicit import syntax while retaining the Cargo dependency boundary.
    match tree {
        // A nested module below the package cannot stand in for the direct derive.
        syn::UseTree::Path(path) => {
            // Only one package component may precede the derive.
            !inside_package
                && packages.contains(&path.ident.to_string())
                && imports_thiserror(&path.tree, alias, packages, true)
        }
        // Inspect grouped imports independently.
        syn::UseTree::Group(group) => group
            .items
            .iter()
            .any(|tree| imports_thiserror(tree, alias, packages, inside_package)),
        // The original name must match the derive token.
        syn::UseTree::Name(name) => inside_package && name.ident == ERROR && alias == ERROR,
        // A local rename may legitimately differ from Error.
        syn::UseTree::Rename(rename) => {
            // Compare the local alias with the declaration site.
            inside_package && rename.ident == ERROR && rename.rename == *alias
        }
        // Wildcards need semantic resolution.
        syn::UseTree::Glob(_) => false,
    }
}

#[cfg(test)]
mod test_support_for_check_shared_items;

#[cfg(test)]
mod tests_for_belongs_to;

#[cfg(test)]
mod tests_for_contains;

#[cfg(test)]
mod tests_for_definition;

#[cfg(test)]
mod tests_for_derive_paths;

#[cfg(test)]
mod tests_for_index_modules;

#[cfg(test)]
mod tests_for_module_at;

#[cfg(test)]
mod tests_for_owning_module_at;

#[cfg(test)]
mod tests_for_visit_item;

#[cfg(test)]
mod tests_for_visit_path_segment;

#[cfg(test)]
mod tests_for_visit_use_rename;

#[cfg(test)]
mod tests_for_alias_users;

#[cfg(test)]
mod tests_for_check_shared_items;

#[cfg(test)]
mod tests_for_derives_thiserror;

#[cfg(test)]
mod tests_for_discover;

#[cfg(test)]
mod tests_for_error_import;

#[cfg(test)]
mod tests_for_imports_at;

#[cfg(test)]
mod tests_for_imports_thiserror;

#[cfg(test)]
mod tests_for_manual_error_definitions;

#[cfg(test)]
mod tests_for_resolve;

#[cfg(test)]
mod tests_for_shared_definition;

#[cfg(test)]
mod tests_for_standard_error_source;

#[cfg(test)]
mod tests_for_unresolved_error_path;
