use std::fs::{self, File};
use std::io::{self, BufReader, IsTerminal, Write};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use boring_linter::Diagnostic;
use boring_linter::general::IntentBoundaries;
use boring_linter::general::{LENGTH_RULE, check_commit_body};
use boring_linter::git_worktree::Worktree;
use boring_linter::rust::{DatabaseConfig, check_operation, check_rust_analyzer};
use clap::{Parser, Subcommand, ValueEnum};

mod funcs_for_github_run_cli;
use funcs_for_github_run_cli::{GitHubRunArgs, run_github_run};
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

mod funcs_for_review_record_cli;
use funcs_for_review_record_cli::{ReviewRecordArgs, run_review_record};
mod funcs_for_review_snapshot_cli;
use funcs_for_review_snapshot_cli::{ReviewSnapshotArgs, run_review_snapshot};

mod funcs_for_rust_docs_cli;
use funcs_for_rust_docs_cli::run_rust_docs;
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

mod funcs_for_check_cli;
mod funcs_for_intent_comments_cli;
use funcs_for_intent_comments_cli::run_intent_comments;
mod funcs_for_nesting_cli;
use funcs_for_check_cli::run_check;
use funcs_for_nesting_cli::{NestingArgs, run_nesting};

mod funcs_for_source_checks_cli;
use funcs_for_source_checks_cli::{
    StringMatchArgs, run_python_results, run_python_strings, run_rust_results, run_rust_strings,
    run_rust_types,
};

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

#[derive(ValueEnum, Clone, Copy, PartialEq, Eq)]
enum Boundary {
    BlankLine,
    Brace,
    Indentation,
    Keyword,
}

#[derive(Subcommand)]
enum Command {
    /// Require Cargo to enable the native missing_docs lint.
    CheckRustDocs {
        #[arg(default_value = "Cargo.toml")]
        manifest: PathBuf,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Review explicit std::any::Any and core::any::Any types in Rust source.
    CheckRustTypes {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Review Rust match expressions with several distinct string literal patterns.
    CheckRustStrings(StringMatchArgs),
    /// Review Python match statements with several distinct string literal patterns.
    CheckPythonStrings(StringMatchArgs),
    /// Review explicitly written Rust tuple return payloads.
    CheckRustResults {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Review fixed tuple return annotations on Python module-level functions.
    CheckPythonResults {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Review Rust and Python control-flow depth.
    CheckNesting(NestingArgs),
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
    /// Check required job and step outcomes in a GitHub Actions jobs response.
    CheckGithubRun(GitHubRunArgs),
    /// Check declared release job dependencies in a GitHub Actions workflow.
    CheckGithubReleaseNeeds(WorkflowArgs),

    /// Check applied migrations against an explicit Git baseline.
    CheckMigrations(MigrationArgs),
    /// Review Rust and Python logic block candidates for preceding intent comments.
    CheckIntentComments {
        files: Vec<PathBuf>,
        /// Candidate boundary signals to use.
        #[arg(
            long = "boundary",
            value_enum,
            value_delimiter = ',',
            default_value = "blank-line,brace,indentation,keyword"
        )]
        boundaries: Vec<Boundary>,
        /// Rust keywords that mark statements or declarations for review.
        #[arg(long = "rust-comment-keyword", value_delimiter = ',', default_value = "struct,enum,trait", value_parser = parse_comment_keyword)]
        rust_keywords: Vec<String>,
        /// Python keywords that mark statements or declarations for review.
        #[arg(long = "python-comment-keyword", value_delimiter = ',', default_value = "class", value_parser = parse_comment_keyword)]
        python_keywords: Vec<String>,
        /// Minimum brace depth. A function body starts at depth one.
        #[arg(long, default_value = "2")]
        brace_depth: NonZeroUsize,
        /// Minimum indentation level after a change in indentation.
        #[arg(long, default_value = "2")]
        indent_depth: NonZeroUsize,
        /// Spaces per indentation level. Each tab counts as one level.
        #[arg(long, default_value = "4")]
        indent_width: NonZeroUsize,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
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
    /// Check a work unit review record and its final Git snapshot.
    CheckReviewRecord(ReviewRecordArgs),
    /// Capture or compare the exact staged change that was reviewed.
    ReviewSnapshot(ReviewSnapshotArgs),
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

fn parse_comment_keyword(word: &str) -> Result<String, String> {
    let mut bytes = word.bytes();
    if bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return Ok(word.to_owned());
    }
    Err("expected one keyword, or a comma-separated list of keywords".into())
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
        Command::CheckRustDocs { manifest, format } => run_rust_docs(&manifest, format),
        Command::CheckRustTypes { files, format } => run_rust_types(&files, format),
        Command::CheckRustStrings(args) => run_rust_strings(args),
        Command::CheckPythonStrings(args) => run_python_strings(args),
        Command::CheckRustResults { files, format } => run_rust_results(&files, format),
        Command::CheckPythonResults { files, format } => run_python_results(&files, format),
        Command::CheckNesting(args) => run_nesting(args),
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
        Command::CheckGithubRun(args) => run_github_run(args),
        Command::CheckGithubReleaseNeeds(args) => run_workflow(args),

        Command::CheckMigrations(args) => run_migrations(args),
        Command::CheckIntentComments {
            files,
            boundaries,
            rust_keywords,
            python_keywords,
            brace_depth,
            indent_depth,
            indent_width,
            format,
        } => {
            let keywords_enabled = boundaries.contains(&Boundary::Keyword);
            let rust = IntentBoundaries {
                blank_line: boundaries.contains(&Boundary::BlankLine),
                brace: boundaries.contains(&Boundary::Brace),
                indentation: boundaries.contains(&Boundary::Indentation),
                keywords: if keywords_enabled {
                    rust_keywords
                } else {
                    Vec::new()
                },
                brace_depth,
                indent_depth,
                indent_width,
            };
            let python = IntentBoundaries {
                brace: false,
                keywords: if keywords_enabled {
                    python_keywords
                } else {
                    Vec::new()
                },
                ..rust.clone()
            };
            run_intent_comments(&files, format, &rust, &python)
        }
        Command::CheckRustAnalyzer { settings, format } => run_rust_analyzer(&settings, format),
        Command::Check {
            files,
            staged,
            config,
            format,
            reason,
            ..
        } => run_check(files, config, format, reason, staged),
        Command::CheckReviewRecord(args) => run_review_record(args),
        Command::ReviewSnapshot(args) => run_review_snapshot(args),
        Command::CheckCommit { message, format } => run_commit(&message, format),
        Command::CheckDb { manifest, format } => run_db(&manifest, format),
    }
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
