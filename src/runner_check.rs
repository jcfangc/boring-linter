//! Read-only SQLx runner evidence shared with the installer.
use crate::rules::by_number;
use boring_linter::consts::{RUNNER_NUMBER as NUMBER, RUNNER_SCRIPT as SCRIPT};
use boring_linter::{Diagnostic, Severity};
use std::{fs, io, path::Path};
const CONFIG: &str = ".cargo/config.toml";
const LEGACY_CONFIG: &str = ".cargo/config";
const LEGACY_CONFLICT: &str = "Existing .cargo/config takes precedence";
const TARGET: &str = "target";
const UNIX: &str = "cfg(unix)";
const RUNNER: &str = "runner";
const REPOSITORY: &str = ".";
const FIRST_LINE: usize = 1;
const SEPARATOR: &str = ". ";
#[cfg(unix)]
const OWNER_EXECUTE: u32 = 0o100;
#[cfg(unix)]
const NO_BITS: u32 = 0;

// The installer must use exactly the names and template bytes reviewed by check.
pub(crate) struct Artifact {
    pub(crate) name: &'static str,
    pub(crate) bytes: &'static [u8],
}
const FILES: &[Artifact] = &[
    Artifact {
        name: SCRIPT,
        bytes: include_bytes!("../templates/cargo_runner.py"),
    },
    Artifact {
        name: CONFIG,
        bytes: include_bytes!("../templates/cargo_config.toml"),
    },
];

// Conflicts take precedence over missing files for the whole installation.
#[derive(Default)]
pub(crate) struct Plan {
    pub(crate) missing: Vec<&'static Artifact>,
    pub(crate) conflicts: Vec<String>,
}

fn configured(bytes: &[u8]) -> bool {
    // Parsing the whole document rejects duplicate and malformed runner definitions.
    let Ok(doc) = toml::from_slice::<toml::Value>(bytes) else {
        // An unreadable custom configuration must stay untouched.
        return false;
    };
    // Require the canonical target, independently of table order.
    let Some(targets) = doc.get(TARGET).and_then(toml::Value::as_table) else {
        // A global build setting cannot register this target runner.
        return false;
    };
    // A target triple can override the Unix runner even with the standard default.
    if targets
        .iter()
        // boring:reason[26] TOML table iteration supplies each target key with its settings in one lookup.
        .any(|(key, entry)| key != UNIX && entry.get(RUNNER).is_some())
    {
        // Preserve user precedence choices for explicit review.
        return false;
    }
    let runner = targets.get(UNIX).and_then(|entry| entry.get(RUNNER));
    // Cargo accepts either a program string or a one-element command array.
    match runner {
        // Use exact paths, without normalizing custom commands.
        Some(toml::Value::String(path)) => path == SCRIPT,
        // Extra arguments change the invocation contract.
        Some(toml::Value::Array(args)) => {
            // Accept only the script path with no injected flags.
            matches!(args.as_slice(),[toml::Value::String(path)] if path==SCRIPT)
        }
        // A missing or wrongly typed runner cannot execute the template.
        _ => false,
    }
}

fn runnable(meta: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        // The repository owner needs direct execute permission.
        use std::os::unix::fs::PermissionsExt;
        // Group and world execute permissions cannot substitute for owner execute.
        meta.permissions().mode() & OWNER_EXECUTE != NO_BITS
    }
    #[cfg(not(unix))]
    {
        // Unix permission bits have no equivalent in portable filesystem metadata.
        let _ = meta;
        true
    }
}

fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    // Only NotFound means a file can safely be created.
    fs::symlink_metadata(path).map(Some).or_else(|error| {
        // All other failures leave ownership unresolved.
        if error.kind() != io::ErrorKind::NotFound {
            // Permission errors must not authorize creation.
            return Err(error);
        }
        Ok(None)
    })
}

impl Plan {
    pub(crate) fn inspect(root: &Path) -> io::Result<Self> {
        let mut plan = Self::default();
        // Check the entire pair before creating either file.
        for artifact in FILES {
            // Record every conflict before the installer may act.
            plan.file(root, artifact)?;
        }
        Ok(plan)
        // boring:reason[51] The last template may block installation of all earlier candidates.
    }

    fn file(&mut self, root: &Path, artifact: &'static Artifact) -> io::Result<()> {
        let name = artifact.name;
        let path = root.join(name);
        let parent = path.parent().unwrap();
        // Refuse redirected destinations and non-directory parents before inspecting children.
        if metadata(parent)?.is_some_and(|m| !m.is_dir()) {
            // A redirected parent could write outside the checkout.
            self.conflicts.push(format!("Unsafe parent of {name}"));
            return Ok(());
        }
        // Cargo prefers a legacy extensionless config to config.toml.
        if name == CONFIG && metadata(&root.join(LEGACY_CONFIG))?.is_some() {
            // Avoid installing a second file Cargo will ignore.
            self.conflicts.push(LEGACY_CONFLICT.into());
            return Ok(());
        }
        // Missing files are the only write candidates.
        let Some(metadata) = metadata(&path)? else {
            // Retain the exact embedded artifact for atomic installation.
            self.missing.push(artifact);
            return Ok(());
        };
        // Reject symlinks, pipes and directories without opening them.
        if !metadata.is_file() {
            // Do not follow links or block on a pipe.
            self.conflicts.push(format!("Expected regular file {name}"));
            return Ok(());
        }
        let actual = fs::read(path)?;
        // The script must be executable and byte-identical; configuration is checked structurally.
        let valid = if name == SCRIPT {
            // Match both the executable mode and the published contents.
            actual == artifact.bytes && runnable(&metadata)
        } else {
            // Additional unrelated Cargo settings are allowed.
            configured(&actual)
        };
        // Do not repair custom or edited files implicitly.
        if !valid {
            // The user decides how to reconcile an existing implementation.
            self.conflicts
                .push(format!("Nonstandard or inactive {name}"))
        }
        Ok(())
    }
}

pub(crate) fn check(root: &Path) -> io::Result<Option<Diagnostic<'static>>> {
    let plan = Plan::inspect(root)?;
    let mut issues = plan.conflicts;
    issues.extend(
        plan.missing
            .iter()
            .map(|artifact| format!("Missing {}", artifact.name)),
    );
    let rule = by_number(NUMBER).unwrap();
    Ok((!issues.is_empty()).then(|| Diagnostic {
        path: Path::new(REPOSITORY),
        line: FIRST_LINE,
        rule: rule.code,
        severity: Severity::Review,
        cause: issues.join(SEPARATOR),
        remedy: rule.requirements,
        exemption_reason: None,
    }))
    // boring:reason[51] Missing paths append to the existing conflict buffer before joining the message.
}

pub(crate) fn enabled(sqlx: bool, rules: &[u16]) -> bool {
    sqlx && (rules.is_empty() || rules.contains(&NUMBER))
}

#[cfg(test)]
mod tests_for_configured;

#[cfg(test)]
mod tests_for_runnable;

#[cfg(test)]
mod tests_for_metadata;

#[cfg(test)]
mod tests_for_inspect;

#[cfg(test)]
mod tests_for_file;

#[cfg(test)]
mod tests_for_check;

#[cfg(test)]
mod tests_for_enabled;
