use std::io;
use std::path::Path;

use super::funcs_for_cargo_metadata::read_cargo_package;

pub fn has_proptest_dependency(manifest: &Path) -> io::Result<bool> {
    let package = read_cargo_package(manifest)?;
    Ok(package.dependencies.iter().any(|dependency| {
        dependency.name == "proptest" && matches!(dependency.kind.as_deref(), None | Some("dev"))
    }))
}
