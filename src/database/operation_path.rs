//! Recognize the declared database operation layout.

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use boring_linter::rust::SqlxFileReference;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OperationKind {
    Query,
    Mutation,
    Other,
}

// The suffix is structural, independent of the crate's location in a workspace.
// Integration test mirrors are not production operation implementations.
pub(super) fn operation_kind(path: &Path) -> Option<OperationKind> {
    if path.file_stem()? == "mod" {
        return None;
    }
    let relations = path.parent()?;
    let kind = relations.parent()?;
    let databases = kind.parent()?;
    if databases.file_name()? != "databases"
        || databases
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|name| name == "tests")
    {
        return None;
    }
    match kind.file_name()?.to_str()? {
        "query" => Some(OperationKind::Query),
        "mutation" => Some(OperationKind::Mutation),
        _ => Some(OperationKind::Other),
    }
}

pub(super) fn is_operation(path: &Path) -> bool {
    operation_kind(path).is_some()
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
        candidate.with_extension("") == source.with_extension("")
            && companions.contains(candidate.as_path())
    })
}

pub(super) fn resolve_reference(
    root: &Path,
    source: &Path,
    reference: &SqlxFileReference,
) -> Option<PathBuf> {
    let (base, reference) = match reference {
        SqlxFileReference::SourceRelative(file) => (source.parent(), file),
        SqlxFileReference::CrateRelative(file) => (crate_base(root, source), file),
    };
    let mut candidate = base?.to_path_buf();
    for component in Path::new(reference).components() {
        match component {
            Component::Normal(name) => candidate.push(name),
            Component::CurDir => {}
            // Parent traversal can cross a symlink. Leave it unresolved.
            _ => return None,
        }
    }
    Some(candidate)
}

fn crate_base<'a>(root: &Path, source: &'a Path) -> Option<&'a Path> {
    if operation_kind(source).is_none() {
        let base = source.ancestors().skip(1).find(|parent| {
            root.join(parent)
                .join("Cargo.toml")
                .symlink_metadata()
                .is_ok()
        })?;
        return root
            .join(base)
            .join("Cargo.toml")
            .symlink_metadata()
            .is_ok_and(|meta| meta.is_file())
            .then_some(base);
    }
    let operation_root = source.ancestors().nth(4)?;
    let base = if operation_root.file_name().is_some_and(|name| name == "src") {
        operation_root.parent()?
    } else {
        operation_root
    };
    // Confirm the conventional crate root without invoking Cargo metadata.
    let manifest_base = source.ancestors().skip(1).find(|parent| {
        root.join(parent)
            .join("Cargo.toml")
            .symlink_metadata()
            .is_ok()
    })?;
    (manifest_base == base
        && root
            .join(base)
            .join("Cargo.toml")
            .symlink_metadata()
            .is_ok_and(|metadata| metadata.is_file()))
    .then_some(base)
}
