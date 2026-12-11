use std::fs::{self, File};
use std::io::{self, BufReader, IsTerminal, Write};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use boring_linter::general::{IntentBoundaries, LENGTH_RULE, check_commit_body, check_length};
use boring_linter::git_worktree::Worktree;
use boring_linter::rust::{
    DatabaseConfig, check_intent_comments, check_operation, check_rust_analyzer,
};
use boring_linter::{Config, Diagnostic, Severity};
use clap::{Parser, Subcommand, ValueEnum};

mod funcs_for_rust_docs_cli;
use funcs_for_rust_docs_cli::run_rust_docs;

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

fn run_intent_comments(
    files: &[PathBuf],
    format: Format,
    rust_boundaries: &IntentBoundaries,
    python_boundaries: &IntentBoundaries,
) -> io::Result<bool> {
    let worktree = Worktree::discover((!files.is_empty()).then_some(files))?;
    let mut findings = Vec::new();
    for path in &worktree.sources {
        let python = path.extension().is_some_and(|ext| ext == "py");
        let boundaries = if python {
            python_boundaries
        } else {
            rust_boundaries
        };
        if python
            && !boundaries.blank_line
            && !boundaries.indentation
            && boundaries.keywords.is_empty()
        {
            continue;
        }
        let full_path = worktree.root.join(path);
        let checked = (|| {
            validate_file(&full_path)?;
            let source = fs::read_to_string(full_path)?;
            if python {
                boring_linter::python::check_intent_comments(path, &source, boundaries)
                    .map_err(io::Error::other)
            } else {
                check_intent_comments(path, &source, boundaries).map_err(io::Error::other)
            }
        })();
        findings.extend(
            checked.map_err(|error| io::Error::other(format!("{}: {error}", human_path(path))))?,
        );
    }
    render(io::stdout().lock(), format, &findings)?;
    Ok(!findings.is_empty())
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
