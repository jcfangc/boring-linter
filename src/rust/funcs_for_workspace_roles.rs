use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use super::funcs_for_cargo_metadata::read_cargo_metadata;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkspaceRole {
    Common,
    Backend,
    Cli,
}

pub struct RoleDependency {
    pub manifest: PathBuf,
    pub from: String,
    pub to: String,
    pub from_role: WorkspaceRole,
    pub to_role: WorkspaceRole,
}

pub fn check_workspace_roles(
    manifest: &Path,
    assignments: impl IntoIterator<Item = (String, WorkspaceRole)>,
) -> io::Result<Vec<RoleDependency>> {
    let metadata = read_cargo_metadata(manifest)?;
    let members: BTreeMap<_, _> = metadata
        .packages
        .iter()
        .filter(|package| metadata.workspace_members.contains(&package.id))
        .map(|package| (package.name.as_str(), package))
        .collect();
    let mut roles = BTreeMap::new();
    for (name, role) in assignments {
        let package = members.get(name.as_str()).ok_or_else(|| {
            io::Error::other(format!("No Cargo workspace member named {name:?}."))
        })?;
        let directory = package
            .manifest_path
            .parent()
            .ok_or_else(|| io::Error::other("Workspace member manifest has no parent path."))?;
        if roles.insert(directory, (package, role)).is_some() {
            return Err(io::Error::other(format!(
                "Workspace member {name:?} was assigned more than once."
            )));
        }
    }
    let mut findings = Vec::new();
    for (package, from_role) in roles.values() {
        let dependencies: BTreeSet<_> = package
            .dependencies
            .iter()
            .filter_map(|dependency| {
                if dependency.kind.is_none() {
                    dependency.path.as_deref()
                } else {
                    None
                }
            })
            .collect();
        for directory in dependencies {
            let Some((target, to_role)) = roles.get(directory) else {
                continue;
            };
            if matches!(
                (*from_role, *to_role),
                (
                    WorkspaceRole::Common,
                    WorkspaceRole::Backend | WorkspaceRole::Cli
                ) | (WorkspaceRole::Backend, WorkspaceRole::Cli)
            ) {
                findings.push(RoleDependency {
                    manifest: package.manifest_path.clone(),
                    from: package.name.clone(),
                    to: target.name.clone(),
                    from_role: *from_role,
                    to_role: *to_role,
                });
            }
        }
    }
    Ok(findings)
}
