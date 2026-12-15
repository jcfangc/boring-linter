use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use super::OwnerModuleFinding;
use super::funcs_for_cargo_metadata::workspace_packages;

pub fn check_workspace_roles(
    root: &Path,
    configured: Option<&BTreeMap<String, String>>,
) -> io::Result<Vec<OwnerModuleFinding>> {
    let defaults = BTreeMap::from([
        ("algos".to_owned(), "algo-".to_owned()),
        ("services".to_owned(), "service-".to_owned()),
        ("contracts".to_owned(), "contract-".to_owned()),
    ]);
    let prefixes = configured.unwrap_or(&defaults);
    if prefixes.iter().any(|(directory, prefix)| {
        let mut components = Path::new(directory).components();
        !matches!(components.next(), Some(std::path::Component::Normal(_)))
            || components.next().is_some()
            || directory.contains(['/', '\\'])
            || prefix.is_empty()
    }) {
        return Err(io::Error::other(
            "crate_prefixes requires top-level directory names and nonempty prefixes",
        ));
    }
    let mut findings = Vec::new();
    for package in workspace_packages(&root.join("Cargo.toml"))? {
        let Ok(path) = package.manifest_path.strip_prefix(root) else {
            continue;
        };
        let mut components = path.iter();
        let Some(role) = components.next().and_then(|role| role.to_str()) else {
            continue;
        };
        if components.next().is_none() {
            continue;
        }
        let Some(prefix) = prefixes.get(role) else {
            continue;
        };
        if !package
            .name
            .strip_prefix(prefix)
            .is_some_and(|suffix| !suffix.is_empty())
        {
            findings.push(OwnerModuleFinding {
                rule: "RUST_WORKSPACE_ROLE_PREFIX",
                path: path.to_owned(),
                line: 1,
                cause: format!(
                    "Cargo package {:?} under {role:?} requires the prefix {prefix:?}.",
                    package.name
                ),
            });
        }
    }
    Ok(findings)
}
