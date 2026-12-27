//! Shared read-only inspection and explicit, non-overwriting installation of the Cargo runner.
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use boring_linter::{Diagnostic, Severity, git_worktree::Worktree, rust};
use tempfile::NamedTempFile;

use crate::{funcs_for_review_workflow_cli::repository_exempt, rules::by_number};

const NUMBER: u16 = 97;
const SCRIPT: &str = "scripts/cargo_runner.py";
const CONFIG: &str = ".cargo/config.toml";
const FILES: [(&str, &[u8]); 2] = [
    (SCRIPT, include_bytes!("../templates/cargo_runner.py")),
    (CONFIG, include_bytes!("../templates/cargo_config.toml")),
];

#[derive(Default)]
struct Plan {
    missing: Vec<(&'static str, &'static [u8])>,
    conflicts: Vec<String>,
}

fn configured(bytes: &[u8]) -> bool {
    // Permit unrelated Cargo settings, but reject competing target runners.
    let Ok(doc) = toml::from_slice::<toml::Value>(bytes) else {
        return false;
    };
    // Without a target table Cargo cannot select the project runner.
    let Some(targets) = doc.get("target").and_then(toml::Value::as_table) else {
        return false;
    };
    let mut runners = targets
        .iter()
        .filter_map(|(key, entry)| Some((key, entry.get("runner")?)));
    // A target triple could override cfg(unix) even when the default looks correct.
    let Some((key, value)) = runners.next() else {
        return false;
    };
    key == "cfg(unix)"
        && runners.next().is_none()
        && (value.as_str() == Some(SCRIPT)
            || value
                .as_array()
                .is_some_and(|a| a.len() == 1 && a[0].as_str() == Some(SCRIPT)))
}

#[cfg(unix)]
fn runnable(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o100 != 0
}

#[cfg(not(unix))]
fn runnable(_: &fs::Metadata) -> bool {
    true
}

fn metadata(path: &Path) -> io::Result<Option<fs::Metadata>> {
    // Only NotFound means a file can safely be created.
    fs::symlink_metadata(path).map(Some).or_else(|error| {
        // All other failures leave ownership unresolved.
        if error.kind() != io::ErrorKind::NotFound {
            return Err(error);
        }
        Ok(None)
    })
}

impl Plan {
    fn inspect(root: &Path) -> io::Result<Self> {
        let mut plan = Self::default();
        // Check the entire pair before creating either file.
        for (name, bytes) in FILES {
            plan.file(root, name, bytes)?;
        }
        Ok(plan)
    }

    fn file(&mut self, root: &Path, name: &'static str, bytes: &'static [u8]) -> io::Result<()> {
        let path = root.join(name);
        let parent = path.parent().unwrap();
        // Refuse redirected destinations and non-directory parents before inspecting children.
        if metadata(parent)?.is_some_and(|m| !m.is_dir()) {
            self.conflicts.push(format!("Unsafe parent of {name}"));
            return Ok(());
        }
        // Cargo prefers a legacy extensionless config to config.toml.
        if name == CONFIG && metadata(&root.join(".cargo/config"))?.is_some() {
            self.conflicts
                .push("Existing .cargo/config takes precedence".into());
            return Ok(());
        }
        // Missing files are the only write candidates.
        let Some(metadata) = metadata(&path)? else {
            self.missing.push((name, bytes));
            return Ok(());
        };
        // Reject symlinks, pipes and directories without opening them.
        if !metadata.is_file() {
            self.conflicts.push(format!("Expected regular file {name}"));
            return Ok(());
        }
        let actual = fs::read(path)?;
        // The script must be executable and byte-identical; configuration is checked structurally.
        let valid = if name == SCRIPT {
            actual == bytes && runnable(&metadata)
        } else {
            // Additional unrelated Cargo settings are allowed.
            configured(&actual)
        };
        // Do not repair custom or edited files implicitly.
        if !valid {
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
            .map(|(name, _)| format!("Missing {name}")),
    );
    let rule = by_number(NUMBER).unwrap();
    Ok((!issues.is_empty()).then(|| Diagnostic {
        path: Path::new("."),
        line: 1,
        rule: rule.code,
        severity: Severity::Review,
        cause: issues.join(". "),
        remedy: rule.requirements,
        exemption_reason: None,
    }))
}

fn create(root: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    let path = root.join(name);
    let dir = path.parent().unwrap();
    // One-level parents only. Recheck immediately before writing.
    if !dir.try_exists()? {
        fs::create_dir(dir)?;
    }
    // Never install through a symbolic link.
    if !fs::symlink_metadata(dir)?.is_dir() {
        return Err(io::Error::other("Unsafe init directory"));
    }
    let mut temp = NamedTempFile::new_in(dir)?;
    temp.write_all(bytes)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Cargo executes the runner directly, relative to the workspace root.
        let mode = if name == SCRIPT {
            0o755
        } else {
            // Cargo configuration is data, never executable.
            0o644
        };
        temp.as_file()
            .set_permissions(fs::Permissions::from_mode(mode))?;
    }
    temp.persist_noclobber(&path).map_err(|e| e.error)?;
    Ok(())
}

pub(crate) fn run(selected: Option<u16>) -> io::Result<bool> {
    let tree = Worktree {
        root: Worktree::root()?,
        sources: Default::default(),
    };
    let mut warning = false;
    let mut matched = false;
    // Running all applicable initializers must not short-circuit on a warning.
    for rule in crate::rules::RULES
        .iter()
        .filter(|rule| selected.is_none_or(|n| n == rule.number))
    {
        // Most checks have no standard artifacts to install.
        let Some(init) = rule.init else { continue };
        matched = true;
        // A repository exemption records the decision to maintain a custom implementation.
        if repository_exempt(&tree.root, rule)? {
            println!("[{}] Exempt. No files changed.", rule.number);
            continue;
        }
        warning |= init(&tree)?;
    }
    // An explicit unsupported selection must not initialize other rules.
    if !matched {
        return Err(io::Error::other("The selected rule has no initializer"));
    }
    Ok(warning)
}

pub(crate) fn install_runner(tree: &Worktree) -> io::Result<bool> {
    // Use exactly the same workspace dependency resolution as the check.
    if !rust::check_database_tests(tree, false, &[NUMBER])?.sqlx_dependency {
        println!("[97] No SQLx dependency found. Nothing to initialize.");
        return Ok(false);
    }
    let plan = Plan::inspect(&tree.root)?;
    // Leave the pair untouched if either artifact belongs to the user.
    if !plan.conflicts.is_empty() {
        eprintln!(
            "[97] {}. No files changed. Configure target.'cfg(unix)'.runner = \"{SCRIPT}\" or document a custom runner with boring exempt 97 --repository --reason <reason>.",
            plan.conflicts.join(". ")
        );
        return Ok(true);
    }
    // Publish the executable first so the configuration never points at an unfinished script.
    for (name, bytes) in &plan.missing {
        create(&tree.root, name, bytes)?;
        println!("[97] Created {name}");
    }
    println!("Files created: {}", plan.missing.len());
    Ok(false)
}
