// boring:reason[110] Both hook and job evidence must use the same command, interpreter and directory resolution rules.
//! theme: script_reuse
//! Resolve workflow and hook commands against their execution directories before comparing script paths.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use boring_linter::git_worktree::tracked_outside;
use serde::Deserialize;

// boring:reason[69] Preserve the defaults.run YAML nesting required by Actions.
#[derive(Default, Deserialize)]
struct Defaults {
    #[serde(default)]
    run: RunDefaults,
}

// Shared shell and directory defaults may be overridden independently.
#[derive(Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct RunDefaults {
    working_directory: Option<PathBuf>,
    shell: Option<String>,
}

// Only workflow defaults and job definitions influence command resolution.
#[derive(Default, Deserialize)]
struct Workflow {
    #[serde(default)]
    defaults: Defaults,
    #[serde(default)]
    jobs: std::collections::BTreeMap<String, Job>,
}

// Reusable jobs without inline steps contribute no local calls.
#[derive(Default, Deserialize)]
struct Job {
    #[serde(default)]
    defaults: Defaults,
    #[serde(default)]
    steps: Vec<Step>,
}

// A uses step may omit run entirely.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Step {
    run: Option<String>,
    working_directory: Option<PathBuf>,
    shell: Option<String>,
}

// A declaration owns its call count before path deduplication.
pub(crate) struct Task {
    pub(crate) path: PathBuf,
    pub(crate) name: String,
    pub(crate) count: usize,
}

// Keep each execution context distinct for directional reporting.
#[derive(Default)]
pub(crate) struct Calls {
    // boring:reason[24] Keep one summary per active task for diagnostics borrowing declaration paths.
    pub(crate) tasks: Vec<Task>,
    // boring:reason[24] Compare the distinct tracked CI paths against hook paths in both directions.
    pub(crate) ci: BTreeSet<PathBuf>,
    // boring:reason[24] Retain distinct hook calls for the reverse difference, bounded by tracked paths.
    pub(crate) hook: BTreeSet<PathBuf>,
}

const WORKFLOWS: &str = ".github/workflows";
const SHORT_YAML: &str = "yml";
const YAML: &str = "yaml";
const BASH: &str = "bash";
const SH: &str = "sh";
const ROOT: &str = "";
const GIT: &str = "git";
const CONFIG: &str = "config";
const PATH_OPTION: &str = "--path";
const GET: &str = "--get";
const HOOKS_PATH: &str = "core.hooksPath";
const PRE_COMMIT: &str = "pre-commit";
const TRACKED_HOOKS: &str = ".githooks";
const NO_CALLS: usize = 0;
const ONE_CALL: usize = 1;
const HOOK_NAMES: &[&str] = &[
    PRE_COMMIT,
    "pre-push",
    "commit-msg",
    "prepare-commit-msg",
    "post-commit",
    "pre-merge-commit",
    "pre-rebase",
    "post-checkout",
    "post-merge",
    "post-rewrite",
    "applypatch-msg",
    "pre-applypatch",
    "post-applypatch",
    "pre-receive",
    "update",
    "post-receive",
    "post-update",
    "push-to-checkout",
    "pre-auto-gc",
    "sendemail-validate",
    "fsmonitor-watchman",
    "reference-transaction",
    "proc-receive",
    "post-index-change",
    "p4-changelist",
    "p4-prepare-changelist",
    "p4-post-changelist",
    "p4-pre-submit",
];
const INSTALLED_HOOKS: &str = "hooks";
const CHANGE_DIR: &str = "cd";
const PUSH_DIR: &str = "pushd";
const POP_DIR: &str = "popd";
const EXEC: &str = "exec";
const ENV: &str = "env";
const PYTHON: &str = "python";
const PYTHON_TWO: &str = "python2";
const PYTHON_THREE: &str = "python3";
const VERSION_PREFIX: &str = "python3.";
const SPLIT: &str = "-S";
const LONG_SPLIT: &str = "--split-string=";
const UNSET: &str = "-u";
const LONG_UNSET: &str = "--unset";
const ARGV_ZERO: &str = "-a";
const LONG_ARGV_ZERO: &str = "--argv0";
const CHDIR: &str = "-C";
const LONG_CHDIR: &str = "--chdir";
const ATTACHED_CHDIR: &str = "--chdir=";
const END_OPTIONS: &str = "--";
const WARNINGS: &str = "-W";
const IMPLEMENTATION: &str = "-X";
const HASH_POLICY: &str = "--check-hash-based-pycs";
const NO_BYTECODE: &str = "-B";
const IGNORE_ENV: &str = "-E";
const ISOLATED: &str = "-I";
const OPTIMIZE: &str = "-O";
const STRIP_DOCS: &str = "-OO";
const SAFE_PATH: &str = "-P";
const NO_USER_SITE: &str = "-s";
const UNBUFFERED: &str = "-u";
const NO_SITE: &str = "-S";
const LINE_ENDINGS: [char; 2] = ['\n', '\r'];
const SHELL_SYNTAX: [char; 8] = ['$', '`', ';', '|', '&', '<', '>', '\\'];
const ASSIGN: char = '=';
const SLASH: char = '/';
const DASH: char = '-';

pub(crate) fn script_calls(
    root: &Path,
    config: &boring_linter::Config,
    inspect_tasks: bool,
) -> io::Result<Calls> {
    let files = tracked_outside(root, &config.skip_directories)?;
    // boring:reason[24] The report owns at most one entry per hook or job with a resolved call.
    let mut tasks = Vec::new();
    let ci = {
        // boring:reason[24] Store each tracked script once regardless of the job matrix.
        let mut seen = BTreeSet::new();
        // Workflow discovery is limited to direct children tracked by Git.
        for path in files.iter().filter(|path| {
            // Nested directories cannot contain workflow entry points.
            path.parent() == Some(Path::new(WORKFLOWS))
                && matches!(
                    path.extension().and_then(|suffix| suffix.to_str()),
                    Some(SHORT_YAML | YAML)
                )
        }) {
            // Bind parse errors to the tracked workflow for actionable diagnostics.
            let content = fs::read_to_string(root.join(path))?;
            let workflow: Workflow = serde_yaml_ng::from_str(&content)
                .map_err(|error| io::Error::other(format!("{path:?}: {error}")))?;
            let Defaults { run: workflow_run } = &workflow.defaults;
            // Each job supplies its own defaults to its steps.
            for job_name in workflow.jobs.keys() {
                // Look up the job by its declaration key for actionable diagnostics.
                let job = &workflow.jobs[job_name];
                // Steps in the same job share one task regardless of their working directories.
                let mut count = NO_CALLS;
                // Keep job overrides local to this job.
                let Defaults { run: job_run } = &job.defaults;
                // Inspect run steps independently because each has a fresh shell.
                for step in &job.steps {
                    // boring:reason[25] An unsupported shell invalidates only this step.
                    if step
                        .shell
                        .as_deref()
                        .or(job_run.shell.as_deref())
                        .or(workflow_run.shell.as_deref())
                        .is_some_and(|shell| !matches!(shell, BASH | SH))
                    {
                        // Avoid interpreting PowerShell or interpreter code as POSIX commands.
                        continue;
                    }
                    // boring:reason[25] Action steps have no command to resolve.
                    let Some(source) = &step.run else {
                        // No shell text is available for this action.
                        continue;
                    };
                    let directory = step
                        .working_directory
                        .as_deref()
                        .or(job_run.working_directory.as_deref())
                        .or(workflow_run.working_directory.as_deref())
                        .unwrap_or(Path::new(ROOT));
                    count += collect_calls(source, directory, &files, &mut |path| {
                        // Reuse still compares normalized paths once per context.
                        seen.insert(path);
                    });
                }
                // boring:reason[25] A setup-only job has no project call to count.
                if inspect_tasks && count > NO_CALLS {
                    // Keep declaration identity separate from resolved project paths.
                    tasks.push(Task {
                        path: path.clone(),
                        name: format!("Job {job_name}"),
                        count,
                    });
                }
                // boring:reason[51] The job total is complete only after the last step.
            }
        }

        // Transfer the complete union after visiting every job.
        seen
        // boring:reason[51] The last job can still contribute a previously unseen path.
    };

    // Resolve the effective hook before allocating the result set.
    let configured = Command::new(GIT)
        .current_dir(root)
        .args([CONFIG, PATH_OPTION, GET, HOOKS_PATH])
        .output()?;
    // A configured hooks directory applies to all events without a fallback.
    let override_dir = configured
        .status
        .success()
        .then(|| String::from_utf8(configured.stdout))
        .transpose()
        .map_err(io::Error::other)?
        .map(|path| root.join(path.trim_end_matches(LINE_ENDINGS)));
    let installed = boring_linter::git_worktree::Worktree::git_dir(root)?.join(INSTALLED_HOOKS);
    // boring:reason[24] Only pre-commit contributes to the existing directional reuse checks.
    let mut hook = BTreeSet::new();
    // Separate hooks are separate tasks even when they share one entry point.
    for &event in HOOK_NAMES
        .iter()
        .filter(|event| inspect_tasks || **event == PRE_COMMIT)
    {
        // Resolve each event independently in fresh clones with only some hooks installed.
        let path = override_dir
            .as_ref()
            .map(|dir| dir.join(event))
            .unwrap_or_else(|| {
                // Prefer the installed event over its tracked template.
                let local = installed.join(event);
                // boring:reason[25] Resolve only a real installed event.
                if local.is_file() {
                    // This hook replaces the checked-in template.
                    local
                // Fresh clones can still check the tracked template.
                } else {
                    // Fall back independently for this event.
                    root.join(TRACKED_HOOKS).join(event)
                }
            });
        // boring:reason[25] Prune excluded directories before opening any hook.
        if config
            .skip_directories
            .iter()
            .any(|dir| path.starts_with(root.join(dir)))
        {
            // Skipping a configured hook must not activate another one.
            continue;
        }
        // boring:reason[25] A missing hook supplies no calls. Surface other read failures.
        let source = match fs::read_to_string(&path) {
            // Inspect plain commands without executing any hook.
            Ok(source) => source,
            // An absent hook is optional.
            // Only NotFound is ignorable.
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            // All other failures would hide part of a declared task.
            Err(error) => return Err(error),
        };
        // Count non-commit events without mixing them into the pre-commit set.
        let mut record = |resolved: PathBuf| {
            // boring:reason[25] Only pre-commit participates in cross-context reuse.
            if event == PRE_COMMIT {
                // The set owns the normalized script path.
                hook.insert(resolved);
            }
        };
        let count = collect_calls(&source, Path::new(ROOT), &files, &mut record);
        // boring:reason[25] Only tasks with a resolved call participate.
        if inspect_tasks && count > NO_CALLS {
            // Prefer repository-relative paths for scoped exemptions.
            tasks.push(Task {
                path: path.strip_prefix(root).unwrap_or(&path).to_owned(),
                name: format!("Hook {event}"),
                count,
            });
        }
        // boring:reason[51] The callback mutates only the pre-commit set during this hook scan.
    }
    Ok(Calls { ci, hook, tasks })
    // boring:reason[51] The optional hook fills the set immediately before ownership transfers.
}

const QUOTE: char = '\'';
const DOUBLE: char = '"';
const ESCAPE: char = '\\';
const COMMENT: char = '#';
const BRANCH_WORDS: &[&str] = &["if", "elif", "then", "else", "while", "until", "do"];
const SEPARATORS: [char; 3] = [';', '&', '|'];

fn commands(line: &str) -> impl Iterator<Item = &str> {
    let mut quoted = None;
    let mut escaped = false;
    let mut comment = false;
    let mut boundary = true;
    // Split only top-level separators. shell_words still parses each command's arguments.
    line.split(move |ch: char| {
        // A comment owns all remaining characters including apparent separators.
        if comment {
            // Leave the trailing comment for shell_words to discard.
            return false;
        }
        // An escaped character cannot change quoting or start a command.
        if escaped {
            // Consume the escape before looking at the following character.
            escaped = false;
            return false;
        }
        // Backslashes have no escape meaning inside single quotes.
        if ch == ESCAPE && quoted != Some(QUOTE) {
            // The escaped character belongs to this word.
            escaped = true;
            boundary = false;
            return false;
        }
        // Quoted command examples are ordinary data.
        if let Some(delimiter) = quoted {
            // Only a matching delimiter can end a quote.
            if delimiter == ch {
                // Resume separator recognition after this closing quote.
                quoted = None;
            }
            return false;
        }
        comment = boundary && ch == COMMENT;
        let separator = SEPARATORS.contains(&ch);
        boundary = ch.is_whitespace() || separator;
        quoted = matches!(ch, QUOTE | DOUBLE).then_some(ch);
        separator
    })
    .map(|segment| {
        // A literal control word introduces another command, including directory changes.
        let trimmed = segment.trim_start();
        trimmed
            .split_whitespace()
            .next()
            .filter(|keyword| BRANCH_WORDS.contains(keyword))
            .and_then(|keyword| trimmed.strip_prefix(keyword))
            .unwrap_or(trimmed)
    })
    // boring:reason[51] The lazy splitter carries its lexical state until the end of this line.
}

fn collect_calls(
    source: &str,
    directory: &Path,
    files: &BTreeSet<PathBuf>,
    found: &mut impl FnMut(PathBuf),
) -> usize {
    // Only compare standalone commands. Stateful shell constructs and expansion
    // cannot establish a path from a line of text.
    if source.lines().flat_map(commands).any(|line| {
        // Whitespace includes tabs separating a builtin from its argument.
        line.split_whitespace()
            .next()
            .is_some_and(|word| matches!(word, CHANGE_DIR | PUSH_DIR | POP_DIR))
    }) {
        // Later relative paths could refer to unrelated files.
        return NO_CALLS;
    }
    let mut count = NO_CALLS;
    // Parse each standalone command without executing the supplied text.
    for line in source.lines().flat_map(commands) {
        // boring:reason[25] Malformed quoting leaves this command unresolved.
        let Ok(words) = shell_words::split(line) else {
            // Keep scanning independently parseable lines.
            continue;
        };
        // boring:reason[25] Only a static path matching a tracked file establishes reuse.
        if let Some(path) = script_path(&words)
            && !path.contains(SHELL_SYNTAX)
            && let Some(path) = normalize(&directory.join(path))
            && files.contains(&path)
        {
            // Collapse repeat calls to the same repository path.
            found(path);
            count += ONE_CALL;
        }
    }
    count
    // boring:reason[51] Return the total after every line in this command block.
}

fn script_path(words: &[String]) -> Option<&str> {
    let mut arguments = words.iter().map(String::as_str);
    let mut command = arguments.find(|word| !word.contains(ASSIGN))?;
    // exec replaces the shell with its operand.
    if command == EXEC {
        // A missing executable cannot establish reuse.
        command = arguments.next()?;
    }
    // env may supply assignments or change the working directory.
    if command.rsplit(SLASH).next()? == ENV {
        // Keep consuming the same cursor after env options.
        let env = env_program(&mut arguments)?;
        // Resolving against the workflow directory after env changed it would
        // silently match a different script with the same name.
        if env.changes_directory {
            // No directory-independent mapping is available.
            return None;
        }
        command = env.program;
    }
    // Bare names depend on PATH unless they identify a supported interpreter.
    match command.rsplit(SLASH).next()? {
        // Python options may consume operands before the script.
        // Recognize versioned interpreter names too.
        name if is_python(name) => python_script(arguments),
        // Shell flags may select source text instead of a file.
        BASH | SH => arguments.next().filter(|arg| !arg.starts_with(DASH)),
        // A slash distinguishes direct execution from PATH lookup.
        // A bare name could resolve outside this repository.
        _ if command.contains(SLASH) => Some(command),
        // No known interpreter or explicit path.
        _ => None,
    }
    // boring:reason[51] The final interpreter consumes the arguments remaining after exec and env.
}

pub(crate) fn is_python(name: &str) -> bool {
    matches!(name, PYTHON | PYTHON_TWO | PYTHON_THREE)
        || name.strip_prefix(VERSION_PREFIX).is_some_and(|version| {
            // Require a decimal minor version rather than a lookalike command.
            !version.is_empty() && version.bytes().all(|byte| byte.is_ascii_digit())
        })
}

// Preserve directory effects separately from interpreter identity.
pub(crate) struct EnvProgram<'a> {
    pub(crate) program: &'a str,
    changes_directory: bool,
}

pub(crate) fn env_program<'a>(words: &mut impl Iterator<Item = &'a str>) -> Option<EnvProgram<'a>> {
    // env accepts both separate and attached -S operands in shebangs.
    let mut changes_directory = false;
    // Option operands must not become the executable name.
    while let Some(word) = words.next() {
        // Support env split-string options with an attached program.
        let value = word
            .strip_prefix(SPLIT)
            .or_else(|| word.strip_prefix(LONG_SPLIT))
            .filter(|rest| !rest.is_empty())
            .unwrap_or(word);
        // boring:reason[25] Each env option consumes a different number of words.
        match value {
            // These options require a variable name or process name.
            UNSET | LONG_UNSET | ARGV_ZERO | LONG_ARGV_ZERO => {
                // Fail closed on a missing option operand.
                words.next()?;
            }
            // A separate directory operand follows.
            CHDIR | LONG_CHDIR => {
                // Record the effect even if subsequent options follow.
                changes_directory = true;
                words.next()?;
            }
            // Attached directory arguments consume no further words.
            // Both short and long spellings embed the operand.
            option if option.starts_with(CHDIR) || option.starts_with(ATTACHED_CHDIR) => {
                // Later assignments cannot undo the change of directory.
                changes_directory = true;
            }
            // Skip switches and environment assignments before the program.
            // Neither a leading dash nor an assignment identifies a program.
            option if option.starts_with(DASH) || option.contains(ASSIGN) => {}
            // The first remaining word starts the child command.
            program => {
                // Leave its arguments for the interpreter parser.
                return Some(EnvProgram {
                    program,
                    changes_directory,
                });
            }
        }
    }
    None
    // boring:reason[51] Any option before the program can change its working directory.
}

// boring:reason[50] Transfer the remaining argument cursor because the caller cannot reuse consumed operands.
fn python_script<'a>(mut args: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    // Only known interpreter options can precede a file. In particular, -c and
    // -m consume code and module names even if the next word looks like a path.
    while let Some(arg) = args.next() {
        // boring:reason[25] Stop at the first operand or unsupported execution mode.
        match arg {
            // The option terminator permits filenames starting with a dash.
            END_OPTIONS => return args.next(),
            // Each of these settings takes exactly one argument.
            WARNINGS | IMPLEMENTATION | HASH_POLICY => {
                // Reject incomplete switches instead of guessing the filename.
                args.next()?;
            }
            // These switches leave the next token available.
            UNBUFFERED | NO_BYTECODE | IGNORE_ENV | ISOLATED | OPTIMIZE | STRIP_DOCS
            | SAFE_PATH | NO_USER_SITE | NO_SITE => {}
            // Unknown modes may execute code without opening a file.
            // Treat a leading dash as an unresolved flag.
            option if option.starts_with(DASH) => return None,
            // The first positional operand is the script.
            script => return Some(script),
        }
    }
    None
}

fn normalize(path: &Path) -> Option<PathBuf> {
    let mut result = PathBuf::new();
    // Resolve parents lexically without traversing the host filesystem.
    for component in path.components() {
        // boring:reason[25] Reject an escape immediately even if later components reenter the tree.
        match component {
            // Append only ordinary relative components.
            Component::Normal(name) => result.push(name),
            // Current directory contributes no path segment.
            Component::CurDir => {}
            // Cancel a parent against an existing local component.
            // Pop must succeed to remain inside the repository.
            Component::ParentDir if result.pop() => {}
            // Absolute paths and excess parents leave the repository.
            _ => return None,
        }
    }
    Some(result)
    // boring:reason[51] A trailing parent can remove the last accumulated component.
}

#[cfg(test)]
mod tests_for_script_calls;

#[cfg(test)]
mod tests_for_commands;

#[cfg(test)]
mod tests_for_collect_calls;

#[cfg(test)]
mod tests_for_script_path;

#[cfg(test)]
mod tests_for_is_python;

#[cfg(test)]
mod tests_for_env_program;

#[cfg(test)]
mod tests_for_python_script;

#[cfg(test)]
mod tests_for_normalize;
