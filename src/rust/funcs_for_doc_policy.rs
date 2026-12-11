use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;
use toml::Value;

#[derive(Deserialize)]
struct CargoMetadata {
    workspace_root: PathBuf,
    workspace_members: Vec<String>,
    packages: Vec<CargoPackage>,
}

#[derive(Deserialize)]
struct CargoPackage {
    id: String,
    manifest_path: PathBuf,
}

fn read_manifest(path: &Path) -> io::Result<Value> {
    let read = || -> io::Result<Value> {
        let source = fs::read_to_string(path)?;
        toml::from_str(&source).map_err(io::Error::other)
    };
    read().map_err(|error| io::Error::other(format!("{path:?}: {error}")))
}

fn missing_docs_enabled(lints: Option<&Value>) -> bool {
    let Some(lint) = lints.and_then(|table| table.get("rust")).and_then(|table| {
        table
            .get("missing_docs")
            .or_else(|| table.get("missing-docs"))
    }) else {
        return false;
    };
    let level = lint.as_str().or_else(|| lint.get("level")?.as_str());
    matches!(level, Some("warn" | "deny" | "forbid"))
}

pub fn manifests_missing_docs(manifest: &Path) -> io::Result<Vec<PathBuf>> {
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
    let metadata: CargoMetadata = serde_json::from_slice(&output.stdout)?;
    let workspace_manifest = metadata.workspace_root.join("Cargo.toml");
    let workspace = read_manifest(&workspace_manifest)?;
    let inherited = workspace
        .get("workspace")
        .and_then(|table| table.get("lints"));
    let mut invalid = Vec::new();
    for package in metadata.packages {
        if !metadata.workspace_members.contains(&package.id)
            || (manifest != workspace_manifest && manifest != package.manifest_path)
        {
            continue;
        }
        let definition = if package.manifest_path == workspace_manifest {
            workspace.clone()
        } else {
            read_manifest(&package.manifest_path)?
        };
        let local = definition.get("lints");
        let lints = if local
            .and_then(|lints| lints.get("workspace"))
            .and_then(Value::as_bool)
            == Some(true)
        {
            inherited
        } else {
            local
        };
        if !missing_docs_enabled(lints) {
            invalid.push(package.manifest_path);
        }
    }
    invalid.sort();
    Ok(invalid)
}
