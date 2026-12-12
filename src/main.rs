use std::fs::{self, File};
use std::io::{self, BufReader, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use boring_linter::general::{LENGTH_RULE, check_commit_body, check_length};
use boring_linter::git_worktree::{StagedFiles, Worktree};
use boring_linter::python::check_type_ignores;
use boring_linter::rust::{DatabaseConfig, check_operation, check_rust_analyzer};
use boring_linter::{Config, Diagnostic, Severity};
use clap::{Parser, Subcommand, ValueEnum};

mod funcs_for_workflow_cli;
use funcs_for_workflow_cli::{WorkflowArgs, run_workflow};

mod funcs_for_migration_cli;
use funcs_for_migration_cli::{MigrationArgs, run_migrations};

mod funcs_for_rust_tests_cli;
mod funcs_for_single_domain_cli;
mod funcs_for_workspace_roles_cli;

use funcs_for_rust_tests_cli::{RustTestArgs, run_rust_tests};
use funcs_for_single_domain_cli::run_single_domain_layout;
use funcs_for_workspace_roles_cli::{WorkspaceRoleArgs, run_workspace_roles};

mod funcs_for_sqlx_metadata_cli;
mod funcs_for_sqlx_queries_cli;
use funcs_for_sqlx_metadata_cli::{SqlxMetadataArgs, run_sqlx_metadata};
use funcs_for_sqlx_queries_cli::{SqlxQueryArgs, run_sqlx_queries};

mod funcs_for_rust_layout_cli;
use funcs_for_rust_layout_cli::run_rust_layout;

mod funcs_for_pyright;
mod funcs_for_python_scripts_cli;
mod funcs_for_python_types_cli;
mod funcs_for_ruff;
use funcs_for_python_scripts_cli::{PythonScriptArgs, run_python_scripts};
use funcs_for_python_types_cli::run_python_types;

mod funcs_for_python_collection_cli;
use funcs_for_python_collection_cli::{PythonCollectionArgs, run_python_collection};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(ValueEnum, Clone, Copy)]
enum Format {
    Human,
    Json,
}

#[derive(Subcommand)]
enum Command {
    /// Verify that pytest can collect the selected Python tests.
    CheckPythonTests(PythonCollectionArgs),
    /// Check formatting and annotations of selected Python engineering scripts.
    CheckPythonScripts(PythonScriptArgs),
    /// Check Python source for type suppression directives.
    CheckPythonTypes {
        files: Vec<PathBuf>,
        /// Also review explicit Any annotations using this Ruff executable.
        #[arg(long)]
        ruff: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Check owner types and modules declared by Rust type_*.rs files.
    CheckRustLayout {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Check versioned query metadata in a SQLx Cargo workspace.
    CheckSqlxMetadata(SqlxMetadataArgs),
    /// Review static string literals passed to SQLx runtime queries.
    CheckSqlxQueries(SqlxQueryArgs),
    /// Verify the proptest dependency of a Cargo package selected for property tests.
    CheckRustPropertyTests(RustTestArgs),
    /// Review dependencies between explicitly assigned Cargo workspace roles.
    CheckRustWorkspaceRoles(WorkspaceRoleArgs),
    /// Review domain wrappers in a Cargo package explicitly selected as single-domain.
    CheckRustSingleDomain {
        #[arg(default_value = "Cargo.toml")]
        manifest: PathBuf,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Check declared release job dependencies in a GitHub Actions workflow.
    CheckGithubReleaseNeeds(WorkflowArgs),

    /// Check applied migrations against an explicit Git baseline.
    CheckMigrations(MigrationArgs),
    /// Check the explicit VS Code JSONC settings file against the Rust Analyzer policy.
    CheckRustAnalyzer {
        settings: PathBuf,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Check declared Rust database operation paths, test mirrors, and SQL pairs.
    CheckDb {
        manifest: PathBuf,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Check the four dimensions in a UTF-8 commit message.
    CheckCommit {
        message: PathBuf,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Check Rust and Python sources in the current Git worktree.
    Check {
        files: Vec<PathBuf>,
        /// Read changed source blobs from the Git index.
        #[arg(long)]
        staged: bool,
        #[arg(long)]
        config: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
        #[arg(long, requires = "reason", value_parser = [LENGTH_RULE])]
        exempt: Option<String>,
        #[arg(long, requires = "exempt")]
        reason: Option<String>,
    },
}

fn configured_files(path: &Path) -> io::Result<Vec<PathBuf>> {
    let config: Config = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    let base = path.parent().unwrap_or(Path::new(""));
    Ok(config
        .files
        .into_iter()
        .map(|file| base.join(file))
        .collect())
}

fn human_path(path: &Path) -> String {
    human_text(&path.to_string_lossy(), true)
}

fn human_text(text: &str, escape_backslash: bool) -> String {
    let mut result = String::new();
    for character in text.chars() {
        // Input-derived values must not introduce extra human diagnostic records.
        if character.is_control()
            || matches!(character, '\u{2028}' | '\u{2029}')
            || (escape_backslash && character == '\\')
        {
            result.extend(character.escape_default());
        } else {
            result.push(character);
        }
    }
    result
}

fn render(
    mut out: io::StdoutLock<'_>,
    format: Format,
    diagnostics: &[Diagnostic<'_>],
) -> io::Result<()> {
    match format {
        Format::Json => {
            serde_json::to_writer(&mut out, diagnostics)?;
            writeln!(out)
        }
        Format::Human => {
            for item in diagnostics {
                write!(
                    out,
                    "{}:{}: {} {} {} {}",
                    human_path(item.path),
                    item.line,
                    item.severity.label(),
                    item.rule,
                    human_text(&item.cause, false),
                    human_text(item.remedy, false)
                )?;
                if let Some(reason) = item.exemption_reason {
                    write!(
                        out,
                        " Exemption reason: {}",
                        human_text(&format!("{reason:?}"), false)
                    )?;
                }
                writeln!(out)?;
            }
            let footer = "Repository: https://github.com/jcfangc/boring-linter  |  Report an issue: https://github.com/jcfangc/boring-linter/issues/new";
            let color = out.is_terminal()
                && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
                && std::env::var_os("TERM")
                    .is_some_and(|value| value != "dumb" && !value.is_empty());
            if color {
                writeln!(out, "\x1b[37m{footer}\x1b[0m")
            } else {
                writeln!(out, "{footer}")
            }
        }
    }
}

fn run_commit(path: &Path, format: Format) -> io::Result<bool> {
    let checked = (|| {
        validate_file(path)?;
        fs::read_to_string(path)
    })();
    let text = checked.map_err(|err| io::Error::other(format!("{}: {err}", human_path(path))))?;
    let finding = check_commit_body(path, &text);
    render(io::stdout().lock(), format, finding.as_slice())?;
    Ok(finding.is_some())
}

fn validate_file(path: &Path) -> io::Result<()> {
    // JSON cannot represent a native non-Unicode path.
    if path.to_str().is_none() {
        return Err(io::Error::other(format!(
            "path is not valid UTF-8: {path:?}"
        )));
    }
    if !fs::metadata(path)?.is_file() {
        return Err(io::Error::other("expected a regular file"));
    }
    Ok(())
}

fn run_db(manifest: &Path, format: Format) -> io::Result<bool> {
    let checked = (|| {
        validate_file(manifest)?;
        let config: DatabaseConfig =
            serde_json::from_reader(BufReader::new(File::open(manifest)?))?;
        config.layouts()
    })();
    let layouts =
        checked.map_err(|error| io::Error::other(format!("{}: {error}", human_path(manifest))))?;
    let root = Worktree::root()?;
    let selected: Vec<_> = layouts
        .iter()
        .flat_map(|entry| std::iter::once(entry.source.as_path()).chain(entry.test_candidate()))
        .map(|path| root.join(path))
        .collect();
    let worktree = Worktree::discover_at(root, Some(&selected))?;
    let mut diagnostics = Vec::new();
    for operation in &layouts {
        diagnostics.extend(check_operation(
            operation,
            &worktree.sources,
            &worktree.root,
        )?);
    }
    render(io::stdout().lock(), format, &diagnostics)?;
    Ok(!diagnostics.is_empty())
}

fn run_rust_analyzer(path: &Path, format: Format) -> io::Result<bool> {
    let checked = (|| {
        validate_file(path)?;
        check_rust_analyzer(path, &fs::read_to_string(path)?)
    })();
    let findings =
        checked.map_err(|error| io::Error::other(format!("{}: {error}", human_path(path))))?;
    render(io::stdout().lock(), format, &findings)?;
    Ok(!findings.is_empty())
}

fn run(command: Command) -> io::Result<bool> {
    match command {
        Command::CheckPythonTests(args) => run_python_collection(args),
        Command::CheckPythonScripts(args) => run_python_scripts(args),
        Command::CheckPythonTypes {
            files,
            format,
            ruff,
        } => run_python_types(&files, format, ruff.as_deref()),
        Command::CheckRustLayout { files, format } => run_rust_layout(&files, format),
        Command::CheckSqlxMetadata(args) => run_sqlx_metadata(args),
        Command::CheckSqlxQueries(args) => run_sqlx_queries(args),
        Command::CheckRustPropertyTests(args) => run_rust_tests(args),
        Command::CheckRustWorkspaceRoles(args) => run_workspace_roles(args),
        Command::CheckRustSingleDomain { manifest, format } => {
            run_single_domain_layout(&manifest, format)
        }
        Command::CheckGithubReleaseNeeds(args) => run_workflow(args),

        Command::CheckMigrations(args) => run_migrations(args),
        Command::CheckRustAnalyzer { settings, format } => run_rust_analyzer(&settings, format),
        Command::Check {
            files,
            staged,
            config,
            format,
            reason,
            ..
        } => run_check(files, config, format, reason, staged),
        Command::CheckCommit { message, format } => run_commit(&message, format),
        Command::CheckDb { manifest, format } => run_db(&manifest, format),
    }
}

fn run_check(
    mut files: Vec<PathBuf>,
    config: Option<PathBuf>,
    format: Format,
    reason: Option<String>,
    staged: bool,
) -> io::Result<bool> {
    let reason = reason.as_deref().map(str::trim);
    if reason.is_some_and(|text| !text.chars().any(is_reason_text)) {
        return Err(io::Error::other(
            "--reason must contain a visible letter or number",
        ));
    }
    let restrict = !files.is_empty() || config.is_some();
    if let Some(path) = config {
        files.extend(
            configured_files(&path)
                .map_err(|err| io::Error::other(format!("{}: {err}", human_path(&path))))?,
        );
    }
    let selectors = restrict.then_some(files.as_slice());
    let mut diagnostics = Vec::new();
    let index;
    let worktree;
    if staged {
        index = StagedFiles::discover(selectors)?;
        for entry in &index.sources {
            let checked = (|| {
                let source = index.read(entry)?;
                check_buffered_source(&entry.path, &source, reason, &mut diagnostics)
            })();
            checked
                .map_err(|err| io::Error::other(format!("{}: {err}", human_path(&entry.path))))?;
        }
    } else {
        worktree = Worktree::discover(selectors)?;
        for path in &worktree.sources {
            let full_path = worktree.root.join(path);
            let checked = (|| {
                validate_file(&full_path)?;
                if path.extension().is_some_and(|extension| extension == "py") {
                    let source = fs::read(&full_path)?;
                    check_buffered_source(path, &source, reason, &mut diagnostics)?;
                } else {
                    diagnostics.extend(check_length(
                        path,
                        BufReader::new(File::open(&full_path)?),
                        reason,
                    )?);
                }
                Ok::<(), io::Error>(())
            })();
            checked.map_err(|err| io::Error::other(format!("{}: {err}", human_path(path))))?;
        }
    }
    render(io::stdout().lock(), format, &diagnostics)?;
    Ok(diagnostics
        .iter()
        .any(|item| !matches!(item.severity, Severity::Exempt)))
}

fn check_buffered_source<'a>(
    path: &'a Path,
    source: &[u8],
    reason: Option<&'a str>,
    diagnostics: &mut Vec<Diagnostic<'a>>,
) -> io::Result<()> {
    diagnostics.extend(check_length(path, source, reason)?);
    if path.extension().is_some_and(|extension| extension == "py") {
        let source = str::from_utf8(source).map_err(io::Error::other)?;
        diagnostics.extend(
            check_type_ignores(path, source)
                .map_err(|error| io::Error::other(format!("{error:?}")))?,
        );
    }
    Ok(())
}

fn is_reason_text(character: char) -> bool {
    // Unicode classifies Hangul fillers as letters although they render blank.
    character.is_alphanumeric()
        && !matches!(character, '\u{115f}' | '\u{1160}' | '\u{3164}' | '\u{ffa0}')
}

fn main() -> ExitCode {
    match run(Cli::parse().command) {
        Ok(findings) => ExitCode::from(u8::from(findings)),
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(2)
        }
    }
}
