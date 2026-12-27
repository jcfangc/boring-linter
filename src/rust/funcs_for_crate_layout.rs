//! theme: crate_layout
//! Check the entry module when a single domain should not introduce an extra namespace.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use syn::Item;
use syn::ext::IdentExt;

use super::funcs_for_cargo_metadata::read_cargo_package;

const LIB: &str = "src/lib.rs";
const MAIN: &str = "src/main.rs";
const PREFIX: &str = "domain_";
const NO_PARENT: &str = "Package manifest has no parent directory.";

// Preserve the declaring entry and identifier location for review.
pub struct DomainWrapper {
    pub path: PathBuf,
    pub line: usize,
    pub name: String,
}

pub fn domain_wrappers(manifest: &Path) -> io::Result<Vec<DomainWrapper>> {
    let package = read_cargo_package(manifest)?;
    let root = package
        .manifest_path
        .parent()
        .ok_or_else(|| io::Error::other(NO_PARENT))?;
    // Check each conventional entry once even when multiple targets share it.
    let entries = [root.join(LIB), root.join(MAIN)];
    let active = entries.iter().filter(|entry| {
        // Cargo can disable implicit targets even when their files exist.
        package
            .targets
            .iter()
            .any(|target| target.src_path == **entry)
    });

    // boring:reason[24] Return an owned report for every direct wrapper in the two active entry files.
    let mut wrappers = Vec::new();
    // Parse active targets only so unused conventional paths cannot produce findings.
    for entry in active {
        // Include the affected entry in syntax errors.
        let source = fs::read_to_string(entry)?;
        let parsed = syn::parse_file(&source)
            .map_err(|error| io::Error::other(format!("{}: {error}", entry.display())))?;
        // Only direct module declarations add a namespace at the crate boundary.
        wrappers.extend(parsed.items.iter().filter_map(|item| {
            // Discard functions, imports and other non-module items.
            let Item::Mod(module) = item else {
                // Non-modules cannot introduce a domain wrapper.
                return None;
            };
            let name = module.ident.unraw().to_string();
            name.starts_with(PREFIX).then(|| DomainWrapper {
                path: entry.clone(),
                line: module.ident.span().start().line,
                name,
            })
        }));
    }
    Ok(wrappers)
    // boring:reason[51] Reports from both active entries must survive until the last parse succeeds.
}
#[cfg(test)]
mod tests_for_domain_wrappers;
