use std::io;
use std::path::Path;

use super::OwnerModuleFinding;
use super::funcs_for_cargo_metadata::workspace_packages;

pub fn check_workspace_roles(root: &Path) -> io::Result<Vec<OwnerModuleFinding>> {
    let mut findings = Vec::new();
    for package in workspace_packages(&root.join("Cargo.toml"))? {
        let Ok(path) = package.manifest_path.strip_prefix(root) else {
            continue;
        };
        let Ok(crate_path) = path.strip_prefix("crates") else {
            continue;
        };
        let mut directories = crate_path.parent().unwrap_or(Path::new("")).iter();
        let cause = match (
            directories.next().and_then(|group| group.to_str()),
            directories.next(),
        ) {
            (Some(group), Some(_)) => {
                let prefix = format!("{group}-");
                if package
                    .name
                    .strip_prefix(&prefix)
                    .is_some_and(|suffix| !suffix.is_empty())
                {
                    continue;
                }
                format!(
                    "Cargo package {:?} under crates/{group}/ requires the prefix {prefix:?} followed by a name.",
                    package.name
                )
            }
            _ => format!(
                "Cargo package {:?} needs a group and a crate directory under crates/.",
                package.name
            ),
        };
        findings.push(OwnerModuleFinding {
            rule: "RUST_WORKSPACE_ROLE_PREFIX",
            path: path.to_owned(),
            line: 1,
            cause,
        });
    }
    Ok(findings)
}
