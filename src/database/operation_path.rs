//! Recognize the declared database operation layout.

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use boring_linter::rust::SqlxFileReference;

const MODULE: &str = "mod";
const DATABASES: &str = "databases";
const TESTS: &str = "tests";
const QUERY: &str = "query";
const MUTATION: &str = "mutation";
const NO_EXTENSION: &str = "";
const BASE_DEPTH: usize = 4;
const SOURCE: &str = "src";
const MANIFEST: &str = "Cargo.toml";

// Preserve invalid categories for the operation-layout rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OperationKind {
    Query,
    Mutation,
    Other,
}

// The suffix is structural, independent of the crate's location in a workspace.
// Integration test mirrors are not production operation implementations.
pub(super) fn operation_kind(path: &Path) -> Option<OperationKind> {
    // Module wiring cannot be a standalone operation.
    if path.file_stem()? == MODULE {
        // Exclude the directory entry point.
        return None;
    }
    let relations = path.parent()?;
    let kind = relations.parent()?;
    let databases = kind.parent()?;
    // Require the structural suffix outside the test mirror.
    if databases.file_name()? != DATABASES
        || databases
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|name| name == TESTS)
    {
        // Unrelated files have no operation kind.
        return None;
    }
    // Only the category component determines the expected effect.
    match kind.file_name()?.to_str()? {
        // Query operations read data.
        QUERY => Some(OperationKind::Query),
        // Mutation operations change data.
        MUTATION => Some(OperationKind::Mutation),
        // Report unsupported categories separately.
        _ => Some(OperationKind::Other),
    }
}

pub(super) fn is_business_operation(path: &Path) -> bool {
    matches!(
        operation_kind(path),
        Some(OperationKind::Query | OperationKind::Mutation)
    )
}

pub(super) fn relation_directory(path: &Path) -> Option<&str> {
    path.parent()?.file_name()?.to_str()
}

// File-backed SQL contributes a complete signature only when its explicit
// reference resolves to a discovered SQL file of the same operation.
pub(super) fn references_companion(
    root: &Path,
    source: &Path,
    reference: &SqlxFileReference,
    companions: &HashSet<&Path>,
) -> bool {
    resolve_reference(root, source, reference).is_some_and(|candidate| {
        // Match the entire path before checking membership.
        candidate.with_extension(NO_EXTENSION) == source.with_extension(NO_EXTENSION)
            && companions.contains(candidate.as_path())
    })
}

pub(super) fn resolve_reference(
    root: &Path,
    source: &Path,
    reference: &SqlxFileReference,
) -> Option<PathBuf> {
    let file;
    // Resolve the base using the semantics of the original macro.
    let base = match reference {
        // include_str! starts at the containing source.
        SqlxFileReference::SourceRelative(value) => {
            // Preserve the source directory even in nested modules.
            file = value;
            source.parent()?
        }
        // SQLx file macros start at the Cargo package.
        SqlxFileReference::CrateRelative(value) => {
            // An unknown package leaves the reference unresolved.
            file = value;
            crate_base(root, source)?
        }
    };
    let mut candidate = base.to_path_buf();
    // Accept only components whose meaning is independent of symlink traversal.
    for component in Path::new(file).components() {
        // boring:reason[25] Every component must stay relative to the selected base.
        match component {
            // Retain directory boundaries.
            Component::Normal(name) => candidate.push(name),
            // A current-directory marker has no effect.
            Component::CurDir => {}
            // Parent traversal can cross a symlink. Leave it unresolved.
            _ => return None,
        }
    }
    Some(candidate)
    // boring:reason[51] Complete the candidate only after validating every component.
}

fn crate_base<'a>(root: &Path, source: &'a Path) -> Option<&'a Path> {
    // Stop at the nearest manifest, including invalid or inaccessible entries.
    let base = source.parent()?.ancestors().find_map(|parent| {
        // Only a confirmed absence permits looking farther up the tree.
        match root.join(parent).join(MANIFEST).symlink_metadata() {
            // Reject a symlink or directory without falling through to another package.
            Ok(meta) => Some(meta.is_file().then_some(parent)),
            // Missing files permit ascent, other failures terminate without a base.
            Err(error) => (error.kind() != std::io::ErrorKind::NotFound).then_some(None),
        }
    })??;
    // Ordinary SQLx calls need no operation layout.
    if operation_kind(source).is_none() {
        // The nearest package is sufficient.
        return Some(base);
    }
    let directory = source.ancestors().nth(BASE_DEPTH)?;
    // A member named src may itself own the manifest.
    let conventional = directory.file_name().is_some_and(|name| name == SOURCE)
        && directory.parent() == Some(base);
    (base == directory || conventional).then_some(base)
}

#[cfg(test)]
mod tests_for_crate_base;
#[cfg(test)]
mod tests_for_is_business_operation;
#[cfg(test)]
mod tests_for_operation_kind;
#[cfg(test)]
mod tests_for_references_companion;
#[cfg(test)]
mod tests_for_relation_directory;
#[cfg(test)]
mod tests_for_resolve_reference;
