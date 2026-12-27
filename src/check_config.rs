//! Resolve the parent project's source boundary before any language parser runs.
use boring_linter::Config;
use boring_linter::git_worktree::StagedFiles;
use std::fs;
use std::io;
use std::path::Path;

const PARTIAL_SELECTION: &str = "Pass --config explicitly to select a partial files list";
const DEFAULT_FILE: &str = "boring-linter.json";
const INVALID_DIRECTORY: &str =
    "skip_directories requires normalized repository-relative directories";
const INVALID_INDEX_PATH: &str = "Staged configuration must be a regular file in the repository";
const INVALID_FILE: &str = "Expected a regular configuration file";
const MISSING_FILE: &str = "Requested configuration not found";

// boring:reason[50] Both the optional path reference and the staged flag implement Copy.
pub(crate) fn load(root: &Path, requested: Option<&Path>, staged: bool) -> io::Result<Config> {
    let default = root.join(DEFAULT_FILE);
    let path = requested.unwrap_or(&default);
    // Never let an unstaged edit silently narrow the index.
    let contents = if staged {
        // Resolve the path inside the snapshot used for source discovery.
        read_index(root, path)?
    } else {
        // Default discovery may run outside a Git checkout.
        read_worktree(path)?
    };
    let Some(bytes) = contents else {
        // Only the conventional file may be absent.
        return requested.map_or_else(
            || Ok(Config::default()),
            |_| Err(io::Error::other(MISSING_FILE)),
        );
    };
    let mut config: Config = serde_json::from_slice(&bytes)
        .map_err(|error| io::Error::other(format!("{path:?}: {error}")))?;
    // Reject aliases, the parent root and paths escaping this project.
    if !config
        .skip_directories
        .iter()
        .all(|dir| crate::rules::is_repo_path(dir))
    {
        // Fail the entire configuration before applying any partial exclusions.
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            INVALID_DIRECTORY,
        ));
    }
    // Automatic discovery must not downgrade a repository gate to a file selector.
    if requested.is_none() && config.files.is_some() {
        // A partial scan must be a deliberate CLI request.
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            PARTIAL_SELECTION,
        ));
    }
    // Explicit file selectors have always been relative to the config location.
    if let Some(files) = &mut config.files
        && let Some(base) = path.parent()
    {
        // Resolve selectors once so all checks see the same file set.
        files.iter_mut().for_each(|file| *file = base.join(&*file));
    }
    Ok(config)
    // boring:reason[51] Rebase selectors in the parsed allocation before returning it. Mutation can end earlier if selectors arrive already rooted.
}

#[cfg(test)]
mod tests_for_load;

fn read_index(root: &Path, path: &Path) -> io::Result<Option<Vec<u8>>> {
    let absolute = std::path::absolute(path)?;
    let relative = absolute
        .strip_prefix(root)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, INVALID_INDEX_PATH))?;
    // A lexical prefix can still contain traversal components.
    if !crate::rules::is_repo_path(relative) {
        // Reject unsafe paths before passing them to Git.
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            INVALID_INDEX_PATH,
        ));
    }
    StagedFiles::read_config(root, relative)
}

fn read_worktree(path: &Path) -> io::Result<Option<Vec<u8>>> {
    // Read the directory entry itself so symlinks cannot redirect the policy.
    match fs::symlink_metadata(path) {
        // Validate the type before opening a potentially blocking device.
        Ok(meta) => {
            // Only regular files can supply policy.
            if !meta.is_file() {
                // A non-file is a configuration error even for implicit discovery.
                return Err(io::Error::new(io::ErrorKind::InvalidInput, INVALID_FILE));
            }
            fs::read(path).map(Some)
        }
        // Explicit and implicit requests share the same missing-file decision.
        Err(error) => {
            // Permission failures must remain visible to the caller.
            if error.kind() != io::ErrorKind::NotFound {
                // Preserve the original OS error for troubleshooting.
                return Err(error);
            }
            Ok(None)
        }
    }
}

#[cfg(test)]
mod tests_for_read_index;
#[cfg(test)]
mod tests_for_read_worktree;
