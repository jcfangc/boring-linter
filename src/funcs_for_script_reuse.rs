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
    shell: Option<String>,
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
                    .or(job.defaults.run.shell.as_deref())
                    .or(workflow.defaults.run.shell.as_deref())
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
        if let Some(path) = script_path(&words)
            && !path.contains(['$', '`', ';', '|', '&', '<', '>', '\\'])
            && let Some(path) = normalize(&directory.join(path))
            && files.contains(&path)
        {
            found.insert(path);
        }
    }
}

fn script_path(words: &[String]) -> Option<&str> {
    let mut arguments = words.iter().map(String::as_str);
    let mut command = arguments.find(|word| !word.contains('='))?;
    if command == "exec" {
        command = arguments.next()?;
    }
    if command.rsplit('/').next()? == "env" {
        let env = env_program(&mut arguments)?;
        // Resolving against the workflow directory after env changed it would
        // silently match a different script with the same name.
        if env.changes_directory {
            return None;
        }
        command = env.program;
    }
    match command.rsplit('/').next()? {
        name if is_python(name) => python_script(arguments),
        "bash" | "sh" => arguments.next().filter(|arg| !arg.starts_with('-')),
        _ if command.contains('/') => Some(command),
        _ => None,
    }
}

pub(crate) fn is_python(name: &str) -> bool {
    matches!(name, "python" | "python2" | "python3")
        || name.strip_prefix("python3.").is_some_and(|version| {
            !version.is_empty() && version.bytes().all(|byte| byte.is_ascii_digit())
        })
}

pub(crate) struct EnvProgram<'a> {
    pub(crate) program: &'a str,
    changes_directory: bool,
}

pub(crate) fn env_program<'a>(words: &mut impl Iterator<Item = &'a str>) -> Option<EnvProgram<'a>> {
    // env accepts both separate and attached -S operands in shebangs.
    let mut changes_directory = false;
    while let Some(word) = words.next() {
        let value = word
            .strip_prefix("-S")
            .or_else(|| word.strip_prefix("--split-string="))
            .filter(|rest| !rest.is_empty())
            .unwrap_or(word);
        match value {
            "-u" | "--unset" | "-a" | "--argv0" => {
                words.next()?;
            }
            "-C" | "--chdir" => {
                changes_directory = true;
                words.next()?;
            }
            option if option.starts_with("-C") || option.starts_with("--chdir=") => {
                changes_directory = true;
            }
            option if option.starts_with('-') || option.contains('=') => {}
            program => {
                return Some(EnvProgram {
                    program,
                    changes_directory,
                });
            }
        }
    }
    None
}

fn python_script<'a>(mut args: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    // Only known interpreter options can precede a file. In particular, -c and
    // -m consume code and module names even if the next word looks like a path.
    while let Some(arg) = args.next() {
        match arg {
            "--" => return args.next(),
            "-W" | "-X" | "--check-hash-based-pycs" => {
                args.next()?;
            }
            "-u" | "-B" | "-E" | "-I" | "-O" | "-OO" | "-P" | "-s" | "-S" => {}
            option if option.starts_with('-') => return None,
            script => return Some(script),
        }
    }
    None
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
