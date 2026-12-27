//! theme: init
//! Explicit, non-overwriting installation of the Cargo runner.
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use boring_linter::{git_worktree::Worktree, rust};
use tempfile::NamedTempFile;

use crate::funcs_for_review_workflow_cli::repository_exempt;
use crate::runner_check::Plan;
use boring_linter::consts::{RUNNER_NUMBER as NUMBER, RUNNER_SCRIPT as SCRIPT};

const UNSAFE_DIR: &str = "Unsafe init directory";
const NO_INIT: &str = "The selected rule has no initializer";
#[cfg(unix)]
const EXECUTABLE: u32 = 0o755;
#[cfg(unix)]
const DATA: u32 = 0o644;

fn create(root: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    let path = root.join(name);
    let dir = path.parent().unwrap();
    // One-level parents only. Recheck immediately before writing.
    if !dir.try_exists()? {
        // Create only the immediate template parent.
        fs::create_dir(dir)?;
    }
    // Never install through a symbolic link.
    if !fs::symlink_metadata(dir)?.is_dir() {
        // Recheck even when the directory was just created.
        return Err(io::Error::other(UNSAFE_DIR));
    }
    let mut temp = NamedTempFile::new_in(dir)?;
    temp.write_all(bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Cargo executes the runner directly, relative to the workspace root.
        let mode = if name == SCRIPT {
            // The workspace owner and CI must be able to launch the script.
            EXECUTABLE
        } else {
            // Cargo configuration is data, never executable.
            DATA
        };
        temp.as_file()
            .set_permissions(fs::Permissions::from_mode(mode))?;
    }
    temp.persist_noclobber(&path).map_err(|e| e.error)?;
    Ok(())
    // boring:reason[51] The temporary file is populated once and consumed by the no-clobber operation.
}

// boring:reason[50] An optional numeric selector is Copy and does not borrow CLI storage.
pub(crate) fn run(selected: Option<u16>) -> io::Result<bool> {
    let mut rules = crate::rules::RULES
        .iter()
        .filter(|rule| rule.init.is_some() && selected.is_none_or(|n| n == rule.number))
        .peekable();
    // Reject unsupported selectors before querying Git or modifying files.
    if rules.peek().is_none() {
        // Never fall back from an unknown rule to all installers.
        return Err(io::Error::other(NO_INIT));
    }
    let tree = Worktree {
        root: Worktree::root()?,
        sources: Default::default(),
    };
    rules.try_fold(false, |warning, rule| {
        // A repository decision preserves the project's custom implementation.
        if repository_exempt(&tree.root, rule)? {
            // Preserve diagnostics from preceding installers.
            println!("[{}] Exempt. No files changed.", rule.number);
            return Ok(warning);
        }
        let init = rule.init.ok_or_else(|| io::Error::other(NO_INIT))?;
        let current = init(&tree)?;
        Ok(warning || current)
    })
    // boring:reason[51] Peek and fold must consume the same catalog iterator without dropping its first rule.
}

pub(crate) fn install_runner(tree: &Worktree) -> io::Result<bool> {
    // Use exactly the same workspace dependency resolution as the check.
    let config = crate::check_config::load(&tree.root, None, false)?;
    // Only SQLx projects need the database lifecycle runner.
    if !rust::DatabaseTestReview::inspect(tree, false, &[NUMBER], &config.skip_directories)?
        .sqlx_dependency
    {
        // Avoid creating configuration in unrelated projects.
        println!("[97] No SQLx dependency found. Nothing to initialize.");
        return Ok(false);
    }
    let plan = Plan::inspect(&tree.root)?;
    // Leave the pair untouched if either artifact belongs to the user.
    if !plan.conflicts.is_empty() {
        // Report the full conflict set before returning a warning.
        eprintln!(
            "[97] {}. No files changed. Configure target.'cfg(unix)'.runner = \"{SCRIPT}\" or document a custom runner with boring exempt 97 --repository --reason <reason>.",
            plan.conflicts.join(". ")
        );
        return Ok(true);
    }
    // Publish the executable first so the configuration never points at an unfinished script.
    for artifact in &plan.missing {
        // Announce creation only after the no-clobber operation succeeds.
        create(&tree.root, artifact.name, artifact.bytes)?;
        println!("[97] Created {}", artifact.name);
    }
    println!("Files created: {}", plan.missing.len());
    Ok(false)
}

#[cfg(test)]
mod tests_for_create;

#[cfg(test)]
mod tests_for_run;

#[cfg(test)]
mod tests_for_install_runner;
