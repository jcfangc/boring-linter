use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use boring_linter::git_worktree::tracked_regular_files;
use serde::Deserialize;

#[derive(Default, Deserialize)]
struct Defaults {
    #[serde(default)]
    run: RunDefaults,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct RunDefaults {
    working_directory: Option<PathBuf>,
}

#[derive(Default, Deserialize)]
struct Workflow {
    #[serde(default)]
    defaults: Defaults,
    #[serde(default)]
    jobs: std::collections::BTreeMap<String, Job>,
}

#[derive(Default, Deserialize)]
struct Job {
    #[serde(default)]
    defaults: Defaults,
    #[serde(default)]
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Step {
    run: Option<String>,
    working_directory: Option<PathBuf>,
    shell: Option<String>,
}

pub(crate) fn script_calls(root: &Path) -> io::Result<(BTreeSet<PathBuf>, BTreeSet<PathBuf>)> {
    let files = tracked_regular_files(root)?;
    let mut ci = BTreeSet::new();
    for path in files.iter().filter(|path| {
        path.parent() == Some(Path::new(".github/workflows"))
            && matches!(
                path.extension().and_then(|suffix| suffix.to_str()),
                Some("yml" | "yaml")
            )
    }) {
        let content = fs::read_to_string(root.join(path))?;
        let workflow: Workflow = serde_yaml_ng::from_str(&content)
            .map_err(|error| io::Error::other(format!("{path:?}: {error}")))?;
        for job in workflow.jobs.values() {
            for step in &job.steps {
                if step
                    .shell
                    .as_deref()
                    .is_some_and(|shell| !matches!(shell, "bash" | "sh"))
                {
                    continue;
                }
                let Some(source) = &step.run else { continue };
                let directory = step
                    .working_directory
                    .as_deref()
                    .or(job.defaults.run.working_directory.as_deref())
                    .or(workflow.defaults.run.working_directory.as_deref())
                    .unwrap_or(Path::new(""));
                collect_calls(source, directory, &files, &mut ci);
            }
        }
    }

    let mut hook = BTreeSet::new();
    let configured = Command::new("git")
        .current_dir(root)
        .args(["config", "--path", "--get", "core.hooksPath"])
        .output()?;
    let candidates = if configured.status.success() {
        let path = String::from_utf8(configured.stdout).map_err(io::Error::other)?;
        vec![
            root.join(path.trim_end_matches(['\n', '\r']))
                .join("pre-commit"),
        ]
    } else {
        let tracked = root.join(".githooks/pre-commit");
        let installed =
            boring_linter::git_worktree::Worktree::git_dir(root)?.join("hooks/pre-commit");
        if installed.is_file() {
            vec![installed]
        } else {
            vec![tracked]
        }
    };
    for path in candidates {
        match fs::read_to_string(path) {
            Ok(source) => collect_calls(&source, Path::new(""), &files, &mut hook),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok((ci, hook))
}

fn collect_calls(
    source: &str,
    directory: &Path,
    files: &BTreeSet<PathBuf>,
    found: &mut BTreeSet<PathBuf>,
) {
    // Only compare standalone commands. Stateful shell constructs and expansion
    // cannot establish a path from a line of text.
    if source
        .lines()
        .any(|line| line.trim_start().starts_with("cd "))
    {
        return;
    }
    for line in source.lines() {
        let Ok(words) = shell_words::split(line) else {
            continue;
        };
        let mut words = words.iter().map(String::as_str);
        let Some(first) = words.find(|word| !word.contains('=')) else {
            continue;
        };
        let command = if first == "exec" {
            words.next().unwrap_or("")
        } else {
            first
        };
        let name = command.rsplit('/').next().unwrap_or(command);
        let path = match name {
            "python" | "python3" | "bash" | "sh" => {
                words.next().filter(|arg| !arg.starts_with('-'))
            }
            _ if command.starts_with("./") => Some(command),
            _ => None,
        };
        if let Some(path) = path
            && !path.contains(['$', '`', ';', '|', '&', '<', '>', '\\'])
            && let Some(path) = normalize(&directory.join(path))
            && files.contains(&path)
        {
            found.insert(path);
        }
    }
}

fn normalize(path: &Path) -> Option<PathBuf> {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(name) => result.push(name),
            Component::CurDir => {}
            Component::ParentDir if result.pop() => {}
            _ => return None,
        }
    }
    Some(result)
}
