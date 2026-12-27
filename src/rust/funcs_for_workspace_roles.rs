//! theme: workspace_roles
//! Derive each crate prefix from its enclosing workspace group and validate the package layout.

use std::io;
use std::path::Path;

use super::OwnerModuleFinding;
use super::funcs_for_cargo_metadata::workspace_packages;

const MANIFEST: &str = "Cargo.toml";
const CRATES: &str = "crates";
const RULE: &str = "RUST_WORKSPACE_ROLE_PREFIX";
const FIRST_LINE: usize = 1;
const PACKAGE_INDEX: usize = 1;

pub fn check_workspace_roles(root: &Path) -> io::Result<Vec<OwnerModuleFinding>> {
    // Match Cargo's absolute paths without resolving member symlinks.
    let root = std::path::absolute(root)?;
    let packages = workspace_packages(&root.join(MANIFEST))?;
    // boring:reason[24] The caller combines reports across checks, with at most one per package here.
    let findings = packages
        .iter()
        .filter_map(|package| {
            // Only members below this checkout's crates directory follow the role convention.
            let path = package.manifest_path.strip_prefix(&root).ok()?;
            let crate_path = path.strip_prefix(CRATES).ok()?;
            let directories = crate_path.parent()?;
            let name = &package.name;
            let group = directories.iter().next().and_then(|part| part.to_str());
            // A valid group must contain a separate crate directory.
            let grouped = group.filter(|_| directories.iter().nth(PACKAGE_INDEX).is_some());
            // Derive the prefix only for complete group paths.
            let cause = if let Some(group) = grouped {
                // The delimiter alone does not identify a concrete package.
                let prefix = format!("{group}-");
                // A matching prefix with a real suffix satisfies this member.
                if name
                    .strip_prefix(&prefix)
                    .is_some_and(|suffix| !suffix.is_empty())
                {
                    // No diagnostic is required for a properly named package.
                    return None;
                }
                format!(
                    "Cargo package {name:?} under crates/{group}/ requires the prefix \
                     {prefix:?} followed by a name."
                )
            // An ungrouped member has no prefix to compare yet.
            } else {
                // Report the missing hierarchy before recommending a rename.
                format!("Cargo package {name:?} needs a group and a crate directory under crates/.")
            };
            // Point to the manifest because a package rename can affect multiple targets.
            Some(OwnerModuleFinding {
                rule: RULE,
                path: path.to_owned(),
                line: FIRST_LINE,
                cause,
            })
        })
        .collect();
    Ok(findings)
}

#[cfg(test)]
mod tests_for_check_workspace_roles;
