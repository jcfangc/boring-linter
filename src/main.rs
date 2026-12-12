use std::fs::{self, File};
use std::io::{self, BufReader};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use boring_linter::general::{IntentBoundaries, LENGTH_RULE, check_commit_body, check_length};
use boring_linter::git_worktree::Worktree;
use boring_linter::rust::{DatabaseConfig, check_operation, check_rust_analyzer};
use boring_linter::{Config, Severity};
use clap::{Parser, Subcommand, ValueEnum};

mod funcs_for_cli_output;
use funcs_for_cli_output::{human_path, render};
mod funcs_for_intent_comments_cli;
mod funcs_for_migration_cli;
mod funcs_for_nesting_cli;
use funcs_for_migration_cli::{MigrationArgs, run_migrations};
use funcs_for_nesting_cli::{NestingArgs, run_nesting};
mod funcs_for_pyright;
mod funcs_for_python_collection_cli;
mod funcs_for_python_scripts_cli;
mod funcs_for_ruff;
use funcs_for_python_scripts_cli::{PythonScriptArgs, run_python_scripts};
mod funcs_for_python_types_cli;
use funcs_for_intent_comments_cli::run_intent_comments;
use funcs_for_python_collection_cli::{PythonCollectionArgs, run_python_collection};
mod funcs_for_rust_docs_cli;
mod funcs_for_rust_layout_cli;
mod funcs_for_rust_tests_cli;
mod funcs_for_source_checks_cli;
use funcs_for_source_checks_cli::{
    SqlxQueryArgs, run_python_results, run_rust_results, run_rust_types, run_sqlx_queries,
};
mod funcs_for_sqlx_metadata_cli;
mod funcs_for_workflow_cli;
use funcs_for_python_types_cli::run_python_types;
use funcs_for_rust_docs_cli::run_rust_docs;
use funcs_for_rust_layout_cli::{run_rust_layout, run_single_domain_layout};
use funcs_for_rust_tests_cli::{RustTestArgs, run_rust_tests};
use funcs_for_sqlx_metadata_cli::{SqlxMetadataArgs, run_sqlx_metadata};
use funcs_for_workflow_cli::{WorkflowArgs, run_workflow};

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
    /// Verify that pytest can collect the selected Python tests.
    CheckPythonTests(PythonCollectionArgs),
    /// Check declared release job dependencies in a GitHub Actions workflow.
    CheckGithubReleaseNeeds(WorkflowArgs),
    /// Check formatting and annotations in selected Python engineering scripts with Ruff.
    CheckPythonScripts(PythonScriptArgs),
    /// Verify the proptest dependency of a Cargo package selected for property tests.
    CheckRustPropertyTests(RustTestArgs),
    /// Review Rust and Python control-flow depth.
    CheckNesting(NestingArgs),
    /// Check applied SQL migrations against an explicit Git baseline.
    CheckMigrations(MigrationArgs),
    /// Check versioned query metadata in a SQLx Cargo workspace.
    CheckSqlxMetadata(SqlxMetadataArgs),
    /// Review static string literals passed to SQLx runtime queries.
    CheckSqlxQueries(SqlxQueryArgs),
    /// Review fixed tuple return annotations on Python module-level functions.
    CheckPythonResults {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Review explicit std::any::Any and core::any::Any types in Rust source.
    CheckRustTypes {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Review explicitly written Rust tuple return payloads.
    CheckRustResults {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Check the owner type declared by Rust type_*.rs files.
    CheckRustLayout {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Review domain wrappers in a Cargo package explicitly selected as single-domain.
    CheckRustSingleDomain {
        #[arg(default_value = "Cargo.toml")]
        manifest: PathBuf,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Check Python source for type suppression directives.
    CheckPythonTypes {
        files: Vec<PathBuf>,
        /// Also review explicit Any annotations using this Ruff executable.
        #[arg(long)]
        ruff: Option<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Require Cargo configuration to enable the native Rust missing_docs lint.
    CheckRustDocs {
        #[arg(default_value = "Cargo.toml")]
        manifest: PathBuf,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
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
    /// Check the four dimensions in a UTF-8 commit message.
    CheckCommit {
        message: PathBuf,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Check Rust and Python sources in the current Git worktree.
    Check {
        files: Vec<PathBuf>,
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

fn configured_files(path: &Path) -> io::Result<Vec<PathBuf>> {
    let config: Config = serde_json::from_reader(BufReader::new(File::open(path)?))?;
    let base = path.parent().unwrap_or(Path::new(""));
    Ok(config
        .files
        .into_iter()
        .map(|file| base.join(file))
        .collect())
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
        Command::CheckGithubReleaseNeeds(args) => run_workflow(args),
        Command::CheckPythonScripts(args) => run_python_scripts(args),
        Command::CheckRustPropertyTests(args) => run_rust_tests(args),
        Command::CheckNesting(args) => run_nesting(args),
        Command::CheckMigrations(args) => run_migrations(args),
        Command::CheckSqlxMetadata(args) => run_sqlx_metadata(args),
        Command::CheckSqlxQueries(args) => run_sqlx_queries(args),
        Command::CheckPythonResults { files, format } => run_python_results(&files, format),
        Command::CheckRustTypes { files, format } => run_rust_types(&files, format),
        Command::CheckRustResults { files, format } => run_rust_results(&files, format),
        Command::CheckRustLayout { files, format } => run_rust_layout(&files, format),
        Command::CheckRustSingleDomain { manifest, format } => {
            run_single_domain_layout(&manifest, format)
        }
        Command::CheckPythonTypes {
            files,
            format,
            ruff,
        } => run_python_types(&files, format, ruff.as_deref()),
        Command::CheckRustDocs { manifest, format } => run_rust_docs(&manifest, format),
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
            config,
            format,
            reason,
            ..
        } => run_check(files, config, format, reason),
        Command::CheckCommit { message, format } => run_commit(&message, format),
        Command::CheckDb { manifest, format } => run_db(&manifest, format),
    }
}

fn run_check(
    mut files: Vec<PathBuf>,
    config: Option<PathBuf>,
    format: Format,
    reason: Option<String>,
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
    let worktree = Worktree::discover(restrict.then_some(files.as_slice()))?;
    let mut diagnostics = Vec::new();
    for path in &worktree.sources {
        let full_path = worktree.root.join(path);
        let checked = (|| {
            validate_file(&full_path)?;
            check_length(path, BufReader::new(File::open(&full_path)?), reason)
        })();
        if let Some(item) =
            checked.map_err(|err| io::Error::other(format!("{}: {err}", human_path(path))))?
        {
            diagnostics.push(item);
        }
    }
    render(io::stdout().lock(), format, &diagnostics)?;
    Ok(diagnostics
        .iter()
        .any(|item| matches!(item.severity, Severity::Review)))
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
