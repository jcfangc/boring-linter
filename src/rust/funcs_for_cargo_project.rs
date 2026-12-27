//! theme: cargo_project
//! Identify a Rust project from the selected source paths.

use std::path::Path;

const MANIFEST: &str = "Cargo.toml";
const RUST: &str = "rs";

pub fn can_check_owner_modules(root: &Path, paths: &[&Path]) -> bool {
    root.join(MANIFEST).is_file()
        && paths
            .iter()
            .any(|path| path.extension().is_some_and(|ext| ext == RUST))
}

#[cfg(test)]
mod tests_for_can_check_owner_modules;
