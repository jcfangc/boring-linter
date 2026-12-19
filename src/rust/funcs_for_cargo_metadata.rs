use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, io};

use serde::Deserialize;

#[derive(Deserialize)]
struct CargoMetadata {
    packages: Vec<CargoPackage>,
}

#[derive(Deserialize)]
pub(super) struct CargoPackage {
    pub(super) name: String,
    pub(super) dependencies: Vec<CargoDependency>,
    pub(super) manifest_path: PathBuf,
    pub(super) targets: Vec<CargoTarget>,
}

#[derive(Deserialize)]
pub(super) struct CargoDependency {
    pub(super) name: String,
    pub(super) rename: Option<String>,
    pub(super) path: Option<PathBuf>,
}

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
        return Err(io::Error::other("Expected a regular Cargo manifest file."));
    }
    let metadata = read_cargo_metadata(&manifest)?;
    metadata
        .packages
        .into_iter()
        .find(|package| package.manifest_path == manifest)
        .ok_or_else(|| io::Error::other("Select the Cargo.toml of a package."))
}

pub(super) fn workspace_packages(manifest: &Path) -> io::Result<Vec<CargoPackage>> {
    Ok(read_cargo_metadata(manifest)?.packages)
}

fn read_cargo_metadata(manifest: &Path) -> io::Result<CargoMetadata> {
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(manifest)
        .output()
        .map_err(|error| io::Error::other(format!("could not run cargo metadata: {error}")))?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    serde_json::from_slice(&output.stdout).map_err(io::Error::other)
}

#[derive(Deserialize)]
struct CargoLocation {
    root: PathBuf,
}

fn locate_cargo_manifest(manifest: &Path) -> io::Result<PathBuf> {
    let mut command = Command::new("cargo");
    command.args([
        "locate-project",
        "--message-format",
        "json",
        "--manifest-path",
    ]);
    command.arg(manifest);
    let output = command.output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "cargo locate-project failed: {}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        )));
    }
    let location: CargoLocation = serde_json::from_slice(&output.stdout)?;
    Ok(location.root)
}
