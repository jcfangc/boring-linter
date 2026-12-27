use std::fs;
use std::io::{self, IsTerminal, Write};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use boring_linter::Diagnostic;
use boring_linter::general::IntentBoundaries;
use clap::{Parser, Subcommand, ValueEnum};

mod funcs_for_single_domain_cli;

use funcs_for_single_domain_cli::run_single_domain_layout;

mod funcs_for_sqlx_queries_cli;
use funcs_for_sqlx_queries_cli::{SqlxQueryArgs, run_sqlx_queries};

mod funcs_for_rust_layout_cli;
use funcs_for_rust_layout_cli::run_rust_layout;

mod funcs_for_python_scripts_cli;
mod funcs_for_python_types_cli;
mod funcs_for_ruff;
mod funcs_for_script_probes;
mod funcs_for_script_reuse;
use funcs_for_python_scripts_cli::{PythonScriptArgs, run_python_scripts};
use funcs_for_python_types_cli::run_python_types;

mod database;
mod funcs_for_check_cli;
mod funcs_for_init;
mod funcs_for_native_type_policy;
mod funcs_for_pytest;
mod funcs_for_review_workflow_cli;
mod funcs_for_script_ratio;
mod funcs_for_source_scan;
mod rules;
use funcs_for_review_workflow_cli::{
    ExemptArgs, ListRulesArgs, ReviewWorkflowArgs, list_rules, run_exempt, run_review_workflow,
};
mod funcs_for_intent_comments_cli;
use funcs_for_intent_comments_cli::run_intent_comments;
mod funcs_for_nesting_cli;
use funcs_for_check_cli::run_check;
use funcs_for_nesting_cli::{NestingArgs, run_nesting};

mod funcs_for_source_checks_cli;
use funcs_for_source_checks_cli::{
    StringMatchArgs, run_literals, run_python_results, run_python_strings, run_rust_results,
    run_rust_strings,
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
    /// Install missing standard files for applicable rules without overwriting existing files.
    Init {
        /// Limit initialization to one supported rule.
        #[arg(long)]
        rule: Option<u16>,
    },
    /// Verify the project rejects the standard Rust Any trait.
    CheckRustTypes {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Review container materialization and branches inside loops.
    CheckLoopUsage {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Review anonymous tuples in Rust and Python.
    CheckTuples {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Review numeric and string literals in Rust and Python.
    CheckLiterals {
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
    /// Check selected Python engineering scripts for explicit source patterns.
    CheckPythonScripts(PythonScriptArgs),
    /// Review explicit Python Any type annotations.
    CheckPythonTypes {
        files: Vec<PathBuf>,
        /// Ruff executable from the selected tool environment.
        #[arg(long, default_value = "ruff")]
        ruff: PathBuf,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Check owner types and modules declared by Rust type_*.rs files.
    CheckRustLayout {
        files: Vec<PathBuf>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
    },
    /// Review runtime SQLx queries and unchecked macros.
    CheckSqlxQueries(SqlxQueryArgs),
    /// Review domain wrappers in a Cargo package explicitly selected as single-domain.
    CheckRustSingleDomain {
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
    /// Prompt for an explicit reviewer workflow decision in this repository.
    CheckReviewWorkflow(ReviewWorkflowArgs),
    /// Print a strict Ruff configuration for review.
    RuffConfig,
    /// List rule numbers, requirements and fingerprints.
    Rules(ListRulesArgs),
    /// Record a reason accepting a rule at a selected scope.
    Exempt(ExemptArgs),
    /// Check Rust, Python, SQL and database test layout in the current Git worktree.
    Check {
        files: Vec<PathBuf>,
        /// Read changed source blobs from the Git index.
        #[arg(long)]
        staged: bool,
        /// Run only the selected built-in source rule numbers.
        #[arg(long = "rule", value_delimiter = ',')]
        rules: Vec<u16>,
        #[arg(long)]
        config: Option<PathBuf>,
        /// Maximum Shell share of tracked Shell and Python lines (0 to 100).
        #[arg(long, value_parser = clap::value_parser!(u8).range(0..=100))]
        max_shell_percent: Option<u8>,
        /// Local Git commit or ref that freezes historical migration files.
        #[arg(long)]
        migration_base: Option<String>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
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
    out: io::StdoutLock<'_>,
    format: Format,
    diagnostics: &[Diagnostic<'_>],
) -> io::Result<()> {
    render_with_rules(out, format, diagnostics, &[])
}

fn render_with_rules(
    mut out: io::StdoutLock<'_>,
    format: Format,
    diagnostics: &[Diagnostic<'_>],
    numbers: &[u16],
) -> io::Result<()> {
    match format {
        Format::Json => {
            #[derive(serde::Serialize)]
            struct NumberedDiagnostic<'a> {
                #[serde(flatten)]
                diagnostic: &'a Diagnostic<'a>,
                rule_number: Option<u16>,
            }
            let diagnostics: Vec<_> = diagnostics
                .iter()
                .map(|diagnostic| NumberedDiagnostic {
                    diagnostic,
                    rule_number: rules::by_code(diagnostic.rule).map(|rule| rule.number),
                })
                .collect();
            serde_json::to_writer(&mut out, &diagnostics)?;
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
                if let Some(rule) = rules::by_code(item.rule) {
                    write!(out, " [rule {}]", rule.number)?;
                }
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
            if !numbers.is_empty() {
                let mut warned = 0;
                let mut passed = 0;
                for &number in numbers {
                    let Some(rule) = rules::by_number(number) else {
                        continue;
                    };
                    let warning = diagnostics.iter().any(|item| {
                        item.rule == rule.code
                            && !matches!(item.severity, boring_linter::Severity::Exempt)
                    });
                    let status = if warning {
                        warned += 1;
                        "warning"
                    } else {
                        passed += 1;
                        "ok"
                    };
                    write!(out, "[{number}] {} ", rule.title)?;
                    if color {
                        let ink = if warning { 33 } else { 32 };
                        writeln!(out, "\x1b[{ink}m{status}\x1b[0m")?;
                    } else {
                        writeln!(out, "{status}")?;
                    }
                }
                writeln!(out, "Summary: {passed} passed, {warned} with warnings")?;
            }
            if color {
                writeln!(out, "\x1b[37m{footer}\x1b[0m")
            } else {
                writeln!(out, "{footer}")
            }
        }
    }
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

fn run(command: Command) -> io::Result<bool> {
    match command {
        Command::Init { rule } => funcs_for_init::run(rule),
        Command::RuffConfig => {
            writeln!(
                io::stdout().lock(),
                "required-version = \"==0.17.7\"\n\n[lint]\nselect = [\"ALL\"]\nextend-select = [\"PLR1702\"]\nignore = [\"COM812\", \"D203\", \"D212\"]\npreview = true\nexplicit-preview-rules = true\n\n[lint.pylint]\nmax-nested-blocks = 2"
            )?;
            Ok(false)
        }
        Command::CheckReviewWorkflow(args) => run_review_workflow(args),
        Command::Rules(args) => list_rules(args),
        Command::Exempt(args) => run_exempt(args),
        Command::CheckRustTypes { files, format } => {
            run_check(files, None, format, false, &[10], None, None)
        }
        Command::CheckLoopUsage { files, format } => {
            funcs_for_source_checks_cli::run_source_review(
                &files,
                format,
                boring_linter::general::SourceReview::Loops,
            )
        }
        Command::CheckTuples { files, format } => funcs_for_source_checks_cli::run_source_review(
            &files,
            format,
            boring_linter::general::SourceReview::Tuples,
        ),
        Command::CheckLiterals { files, format } => run_literals(&files, format),
        Command::CheckRustStrings(args) => run_rust_strings(args),
        Command::CheckPythonStrings(args) => run_python_strings(args),
        Command::CheckRustResults { files, format } => run_rust_results(&files, format),
        Command::CheckPythonResults { files, format } => run_python_results(&files, format),
        Command::CheckNesting(args) => run_nesting(args),
        Command::CheckPythonScripts(args) => run_python_scripts(args),
        Command::CheckPythonTypes {
            files,
            format,
            ruff,
        } => run_python_types(&files, format, &ruff),
        Command::CheckRustLayout { files, format } => run_rust_layout(&files, format),
        Command::CheckSqlxQueries(args) => run_sqlx_queries(args),
        Command::CheckRustSingleDomain { manifest, format } => {
            run_single_domain_layout(&manifest, format)
        }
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
        Command::Check {
            files,
            staged,
            rules,
            config,
            format,
            max_shell_percent,
            migration_base,
        } => run_check(
            files,
            config,
            format,
            staged,
            &rules,
            max_shell_percent,
            migration_base.as_deref(),
        ),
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
