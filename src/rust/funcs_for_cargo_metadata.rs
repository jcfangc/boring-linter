//! theme: cargo_metadata
//! Normalize Cargo package and target metadata into the workspace paths used by the Rust checks.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, io};

use serde::Deserialize;

const CARGO: &str = "cargo";
const METADATA_ARGS: [&str; 5] = [
    "metadata",
    "--no-deps",
    "--format-version",
    "1",
    "--manifest-path",
];
const LOCATE_ARGS: [&str; 4] = [
    "locate-project",
    "--message-format",
    "json",
    "--manifest-path",
];
const REGULAR_FILE: &str = "Expected a regular Cargo manifest file.";
const PACKAGE_REQUIRED: &str = "Select the Cargo.toml of a package.";

// boring:reason[69] Cargo emits a JSON object with a packages key, not a bare array.
#[derive(Deserialize)]
struct CargoMetadata {
    packages: Vec<CargoPackage>,
}

// Keep the identity and dependency edges used by workspace checks.
#[derive(Deserialize)]
pub(super) struct CargoPackage {
    pub(super) name: String,
    pub(super) dependencies: Vec<CargoDependency>,
    pub(super) manifest_path: PathBuf,
    pub(super) targets: Vec<CargoTarget>,
}

// A renamed dependency still points to the original package.
#[derive(Deserialize)]
pub(super) struct CargoDependency {
    pub(super) name: String,
    pub(super) rename: Option<String>,
    pub(super) path: Option<PathBuf>,
}

// Test discovery needs target paths, kinds and feature requirements.
#[derive(Deserialize)]
pub(super) struct CargoTarget {
    pub(super) name: String,
    pub(super) src_path: PathBuf,
    pub(super) kind: Vec<String>,
    pub(super) test: bool,
    #[serde(default, rename = "required-features")]
    pub(super) required_features: Vec<String>,
}

pub(super) fn read_cargo_package(manifest: &Path) -> io::Result<CargoPackage> {
    // Keep the manifest in its workspace context, including file and directory symlinks.
    let manifest = locate_cargo_manifest(manifest)?;
    // Cargo metadata opens the manifest; a FIFO would wait indefinitely.
    if !fs::metadata(&manifest)?.is_file() {
        // Refuse special files before asking Cargo to read their contents.
        return Err(io::Error::other(REGULAR_FILE));
    }
    let metadata = read_cargo_metadata(&manifest)?;
    metadata
        .packages
        .into_iter()
        .find(|package| package.manifest_path == manifest)
        .ok_or_else(|| io::Error::other(PACKAGE_REQUIRED))
}

pub(super) fn workspace_packages(manifest: &Path) -> io::Result<Vec<CargoPackage>> {
    Ok(read_cargo_metadata(manifest)?.packages)
}

fn read_cargo_metadata(manifest: &Path) -> io::Result<CargoMetadata> {
    let output = Command::new(CARGO)
        .args(METADATA_ARGS)
        .arg(manifest)
        .output()
        .map_err(|error| io::Error::other(format!("could not run cargo metadata: {error}")))?;
    // Only successful commands produce a usable JSON document.
    if !output.status.success() {
        // Include the Cargo diagnostic for invalid workspace or manifest state.
        return Err(io::Error::other(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    serde_json::from_slice(&output.stdout).map_err(io::Error::other)
}

// boring:reason[69] Deserialize the root key from the object returned by cargo locate-project.
#[derive(Deserialize)]
struct CargoLocation {
    root: PathBuf,
}

fn locate_cargo_manifest(manifest: &Path) -> io::Result<PathBuf> {
    let output = Command::new(CARGO)
        .args(LOCATE_ARGS)
        .arg(manifest)
        .output()?;
    // Only successful commands produce a usable JSON document.
    if !output.status.success() {
        // Include the Cargo diagnostic for invalid workspace or manifest state.
        return Err(io::Error::other(format!(
            "cargo locate-project failed: {}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    let location: CargoLocation = serde_json::from_slice(&output.stdout)?;
    Ok(location.root)
}
#[cfg(test)]
mod tests_for_locate_cargo_manifest;
#[cfg(test)]
mod tests_for_read_cargo_metadata;
#[cfg(test)]
mod tests_for_read_cargo_package;
#[cfg(test)]
mod tests_for_workspace_packages;
