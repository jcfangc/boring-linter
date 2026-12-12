use std::io;
use std::path::Path;

use super::funcs_for_cargo_metadata::read_cargo_metadata;

pub fn has_proptest_dependency(manifest: &Path) -> io::Result<bool> {
    let metadata = read_cargo_metadata(manifest)?;
    let package = metadata.package(manifest)?;
    Ok(package.dependencies.iter().any(|dependency| {
        dependency.name == "proptest" && matches!(dependency.kind.as_deref(), None | Some("dev"))
    }))
}
