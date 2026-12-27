//! Configuration schema shared by library clients and the command-line loader.
use serde::Deserialize;
use std::path::PathBuf;

// File lists select a partial run. Skipped directories never turn a full run into one.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Select specific files relative to an explicit configuration file.
    pub files: Option<Vec<PathBuf>>,
    /// Maximum percentage of tracked script lines written in shell.
    pub max_shell_percent: Option<u8>,
    /// Literal repository-relative subtrees excluded from this project.
    #[serde(default)]
    pub skip_directories: Vec<PathBuf>,
}
