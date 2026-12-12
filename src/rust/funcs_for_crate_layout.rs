use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use syn::Item;
use syn::ext::IdentExt;

use super::funcs_for_cargo_metadata::read_cargo_metadata;

pub struct DomainWrapper {
    pub path: PathBuf,
    pub line: usize,
    pub name: String,
}

pub fn domain_wrappers(manifest: &Path) -> io::Result<Vec<DomainWrapper>> {
    let metadata = read_cargo_metadata(manifest)?;
    let package = metadata.package(manifest)?;
    let root = manifest
        .parent()
        .ok_or_else(|| io::Error::other("Package manifest has no parent directory."))?;
    let entries = [root.join("src/lib.rs"), root.join("src/main.rs")];
    let active: BTreeSet<_> = package
        .targets
        .iter()
        .map(|target| &target.src_path)
        .filter(|path| entries.contains(path))
        .collect();

    let mut wrappers = Vec::new();
    for entry in active {
        let source = fs::read_to_string(entry)?;
        let parsed = syn::parse_file(&source)
            .map_err(|error| io::Error::other(format!("{}: {error}", entry.display())))?;
        for item in parsed.items {
            let Item::Mod(module) = item else { continue };
            let name = module.ident.unraw().to_string();
            if name.starts_with("domain_") {
                wrappers.push(DomainWrapper {
                    path: entry.clone(),
                    line: module.ident.span().start().line,
                    name,
                });
            }
        }
    }
    Ok(wrappers)
}
