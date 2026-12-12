use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use toml::Value;

use super::funcs_for_cargo_metadata::{locate_cargo_manifest, read_cargo_metadata};

fn read_manifest(path: &Path) -> io::Result<Value> {
    let read = || -> io::Result<Value> {
        let source = fs::read_to_string(path)?;
        toml::from_str(&source).map_err(io::Error::other)
    };
    read().map_err(|error| io::Error::other(format!("{path:?}: {error}")))
}

fn lint_level(lint: &Value) -> Option<&str> {
    lint.as_str().or_else(|| lint.get("level")?.as_str())
}

fn missing_docs_enabled(lints: Option<&Value>) -> bool {
    let Some(rust) = lints.and_then(|table| table.get("rust")) else {
        return false;
    };
    if rust.get("missing-docs").is_some() {
        return false;
    }
    let warnings = rust.get("warnings").and_then(lint_level);
    match rust.get("missing_docs").and_then(lint_level) {
        Some("deny" | "forbid") => true,
        Some("warn") => warnings != Some("allow"),
        _ => false,
    }
}

pub fn manifests_missing_docs(manifest: &Path) -> io::Result<Vec<PathBuf>> {
    let manifest = locate_cargo_manifest(manifest, false)?;
    let metadata = read_cargo_metadata(&manifest)?;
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
