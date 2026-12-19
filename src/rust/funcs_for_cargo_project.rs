//! Identify a Rust project from the selected source paths.

use std::path::Path;

pub fn can_check_owner_modules(root: &Path, paths: &[&Path]) -> bool {
    root.join("Cargo.toml").is_file()
        && paths
            .iter()
            .any(|path| path.extension().is_some_and(|ext| ext == "rs"))
}
