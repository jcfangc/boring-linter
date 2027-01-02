// boring:reason[110] Keep command declarations adjacent to the exhaustive dispatch so each flag can be traced to its handler. Implementations live in their own modules.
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

mod check_config;
mod check_reminders;
mod check_scripts;
mod database;
mod database_selection;
mod funcs_for_check_cli;
mod funcs_for_init;
mod funcs_for_native_type_policy;
mod funcs_for_patch;
mod funcs_for_pytest;
mod funcs_for_review_workflow_cli;
mod funcs_for_script_ratio;
mod funcs_for_source_scan;
mod rules;
mod runner_check;
mod rust_selection;
mod source_selection;
use funcs_for_review_workflow_cli::{
    ExemptionCommand, ListRulesArgs, ReviewWorkflowArgs, list_rules, run_exemption,
    run_review_workflow,
};
mod funcs_for_intent_comments_cli;
use funcs_for_intent_comments_cli::run_intent_comments;
mod funcs_for_nesting_cli;
use funcs_for_check_cli::run_check;
use funcs_for_nesting_cli::{NestingArgs, run_nesting};

mod funcs_for_source_checks_cli;
use funcs_for_source_checks_cli::{SourceCommand, StringMatchArgs};

const IDENTIFIER_SEPARATOR: u8 = b'_';
const INVALID_KEYWORD: &str = "expected one keyword, or a comma-separated list of keywords";
const BACKSLASH: char = '\\';
const ACCEPTED: &str = "accepted";
const REMOVE: &str = "removal_required";
const RENEW: &str = "renewal_required";
const BLOCK: &str = "blocks_check";
const NO_COLOR: &str = "NO_COLOR";
const TERM: &str = "TERM";
const DUMB: &str = "dumb";
const ZERO: usize = 0;
const ONE: usize = 1;
const WARNING: &str = "warning";
const OK: &str = "ok";
const YELLOW: u8 = 33;
const GREEN: u8 = 32;
const REGULAR_FILE_REQUIRED: &str = "expected a regular file";
const RUST_TYPES: &[u16] = &[10];
const EXECUTION_FAILURE: u8 = 2;

const FOOTER: &str = "Repository: https://github.com/jcfangc/boring-linter  |  Report an issue: https://github.com/jcfangc/boring-linter/issues/new";
// boring:reason[69] Clap derives top-level version and subcommand parsing on a Parser container.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

// Keep the wire format independent of the selected rule.
#[derive(ValueEnum, Clone, Copy)]
enum Format {
    Human,
    Json,
}

// Each signal can independently suggest a new block.
#[derive(ValueEnum, Clone, Copy, PartialEq, Eq)]
enum Boundary {
    BlankLine,
    Brace,
    Indentation,
    Keyword,
}

// Retain specialized commands for callers that use their language-specific flags.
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
    /// List rule numbers, requirements and exemption policies.
    Rules(ListRulesArgs),
    /// List active exemptions, explain a decision or record NUMBER with --reason.
    Exempt(ExemptionCommand),
    /// Check Rust, Python, SQL and database test layout in the current Git worktree.
    Check {
        files: Vec<PathBuf>,
        /// Read changed source blobs from the Git index.
        #[arg(long)]
        staged: bool,
        /// Limit source findings to Git hunks plus one neighboring line.
        #[arg(long)]
        patch_only: bool,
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
    // The first byte excludes digits while subsequent bytes allow them.
    if bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == IDENTIFIER_SEPARATOR)
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == IDENTIFIER_SEPARATOR)
    {
        // Preserve case so keyword comparisons stay exact.
        return Ok(word.to_owned());
    }
    Err(INVALID_KEYWORD.into())
    // boring:reason[51] Both stages consume the same cursor to avoid rechecking the leading byte.
}

fn human_path(path: &Path) -> String {
    human_text(&path.to_string_lossy(), true)
}

fn human_text(text: &str, escape_backslash: bool) -> String {
    let mut result = String::new();
    // Process Unicode scalar values without splitting multi-byte characters.
    for character in text.chars() {
        // boring:reason[25] Escape only record separators, controls and ambiguous path backslashes.
        if character.is_control()
            || matches!(character, '\u{2028}' | '\u{2029}')
            || (escape_backslash && character == BACKSLASH)
        {
            // Render escapes as printable ASCII.
            result.extend(character.escape_default());
        } else {
            // Preserve the original scalar.
            result.push(character);
        }
    }
    result
    // boring:reason[51] The final character can still add multiple bytes to the returned string.
}

fn render(
    // boring:reason[50] Transfer the writer to the renderer for the complete record.
    out: impl Write,
    // boring:reason[50] Format is a Copy enum selected by Clap.
    format: Format,
    diagnostics: &[Diagnostic<'_>],
) -> io::Result<()> {
    render_with_rules(out, format, diagnostics, &[])
}

fn render_with_rules(
    // boring:reason[50] Keep the writer owned until the final newline or the first I/O failure.
    mut out: impl Write,
    // boring:reason[50] Format is a Copy enum consumed by this dispatch.
    format: Format,
    diagnostics: &[Diagnostic<'_>],
    numbers: &[u16],
) -> io::Result<()> {
    // JSON has a stable machine contract and no terminal decoration.
    match format {
        // Stream a single array in diagnostic order.
        Format::Json => {
            // Lock evidence carries approval scope rather than a source location.
            #[derive(serde::Serialize)]
            #[serde(untagged)]
            enum Evidence<'a> {
                Lock(&'a boring_linter::LockEvidence),
                Source { path: &'a Path, line: usize },
            }
            // Flatten the public diagnostic while adding CLI-only fields.
            #[derive(serde::Serialize)]
            struct NumberedDiagnostic<'a> {
                #[serde(flatten)]
                diagnostic: &'a Diagnostic<'a>,
                rule_number: Option<u16>,
                evidence: Evidence<'a>,
                impact: &'static str,
                suggestion: &'a str,
            }
            // Serialize borrowed entries directly to avoid a second full diagnostic list.
            let records = diagnostics.iter().map(|diagnostic| NumberedDiagnostic {
                diagnostic,
                // Preserve the exact stale record when available.
                evidence: match &diagnostic.severity {
                    // Retain both recorded and current fingerprints.
                    boring_linter::Severity::Stale(info) => Evidence::Lock(info),
                    // All other findings refer to a source position.
                    _ => Evidence::Source {
                        path: diagnostic.path,
                        line: diagnostic.line,
                    },
                },
                // Distinguish a renewable decision from a removed rule.
                impact: match &diagnostic.severity {
                    // Explicit approval does not block the gate.
                    boring_linter::Severity::Exempt => ACCEPTED,
                    // The lock can outlive a deleted rule.
                    // Without a current rule there is no fingerprint to renew.
                    boring_linter::Severity::Stale(info) if info.current.is_none() => {
                        // Tell automation to remove the obsolete record.
                        REMOVE
                    }
                    // A current rule allows explicit renewal.
                    boring_linter::Severity::Stale(_) => RENEW,
                    // Pending findings and execution errors fail the gate.
                    _ => BLOCK,
                },
                suggestion: diagnostic.remedy,
                // A removed rule may no longer exist in the catalog.
                rule_number: match &diagnostic.severity {
                    // Recover its original number from the lock.
                    boring_linter::Severity::Stale(info) => Some(info.number),
                    // Resolve ordinary findings against the active catalog.
                    _ => rules::by_code(diagnostic.rule).map(|rule| rule.number),
                },
            });
            serde::Serializer::collect_seq(&mut serde_json::Serializer::new(&mut out), records)?;
            writeln!(out)
        }
        // Keep one printable line per finding before the summary.
        Format::Human => {
            // Preserve diagnostic ordering in both output formats.
            for item in diagnostics {
                // Escape source-derived fields before adding terminal metadata.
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
                // boring:reason[25] Only catalogued findings have a stable display number.
                if let Some(rule) = rules::by_code(item.rule) {
                    // Label this specific finding with its CLI selector.
                    write!(out, " [rule {}]", rule.number)?;
                }
                // boring:reason[25] Print an approval only alongside the finding it covers.
                if let Some(reason) = item.exemption_reason {
                    // Quote the reason so embedded line breaks cannot create a new finding.
                    write!(
                        out,
                        " Exemption reason: {}",
                        human_text(&format!("{reason:?}"), false)
                    )?;
                }
                writeln!(out)?;
            }
            let color = io::stdout().is_terminal()
                && std::env::var_os(NO_COLOR).is_none_or(|value| value.is_empty())
                && std::env::var_os(TERM).is_some_and(|value| value != DUMB && !value.is_empty());
            // Commands without a rule list omit the aggregate status.
            if !numbers.is_empty() {
                // Count each rule once, regardless of how many paths triggered it.
                let mut warned = ZERO;
                let mut passed = ZERO;
                // Follow the requested rule order when emitting statuses.
                for &number in numbers {
                    // boring:reason[25] A removed rule still blocks until its lock entry is removed.
                    let Some(rule) = rules::by_number(number) else {
                        // Include unknown entries in the warning count.
                        warned += ONE;
                        writeln!(out, "[{number}] Unknown rule in boring.lock warning")?;
                        continue;
                    };
                    let warning = diagnostics.iter().any(|item| {
                        // Exempt findings alone leave the selected rule green.
                        item.rule == rule.code
                            && !matches!(item.severity, boring_linter::Severity::Exempt)
                    });
                    // boring:reason[25] A single unapproved finding determines the status of its rule.
                    let status = if warning {
                        // Count this rule once before rendering its label.
                        warned += ONE;
                        WARNING
                    } else {
                        // Emit the clean label without incrementing the warning count.
                        passed += ONE;
                        OK
                    };
                    write!(out, "[{number}] {} ", rule.title)?;
                    // boring:reason[25] Only color the status token on a capable terminal.
                    if color {
                        // boring:reason[25] Keep warning and success colors aligned with the textual status.
                        let ink = if warning {
                            // Highlight unresolved findings.
                            YELLOW
                        } else {
                            // Mark a completed check.
                            GREEN
                        };
                        writeln!(out, "\x1b[{ink}m{status}\x1b[0m")?;
                    } else {
                        // Preserve the status spelling for text consumers.
                        writeln!(out, "{status}")?;
                    }
                }
                writeln!(out, "Summary: {passed} passed, {warned} with warnings")?;
                // boring:reason[51] Both counters accumulate through the last rule and feed the summary.
            }
            // Match footer decoration to the status color policy.
            if color {
                // Use light gray to keep feedback links secondary.
                writeln!(out, "\x1b[37m{FOOTER}\x1b[0m")
            } else {
                // Keep the repository URL on the last line.
                writeln!(out, "{FOOTER}")
            }
        }
    }
}

fn validate_file(path: &Path) -> io::Result<()> {
    // JSON cannot represent a native non-Unicode path.
    if path.to_str().is_none() {
        // Fail before producing a lossy JSON path.
        return Err(io::Error::other(format!(
            "path is not valid UTF-8: {path:?}"
        )));
    }
    // Directories cannot be decoded as source files.
    if !fs::metadata(path)?.is_file() {
        // Keep a non-file distinct from a missing path.
        return Err(io::Error::other(REGULAR_FILE_REQUIRED));
    }
    Ok(())
}

// boring:reason[50] Dispatch moves owned paths and option lists directly into the selected command.
fn run(command: Command) -> io::Result<bool> {
    let selected = |files: &[PathBuf]| {
        // Discover a worktree only for commands that need source selection.
        source_selection::discover(boring_linter::git_worktree::Worktree::root()?, files)
    };
    // Route each parsed command without reinterpreting its options.
    match command {
        // Initialization must preserve files that already exist.
        Command::Init { rule } => funcs_for_init::run(rule),
        // Configuration output works outside a checkout.
        Command::RuffConfig => {
            // Print a complete TOML document suitable for redirection.
            writeln!(
                io::stdout().lock(),
                "required-version = \"==0.17.7\"\n\n[lint]\nselect = [\"ALL\"]\nextend-select = [\"PLR1702\"]\nignore = [\"COM812\", \"D203\", \"D212\"]\npreview = true\nexplicit-preview-rules = true\n\n[lint.pylint]\nmax-nested-blocks = 2"
            )?;
            Ok(false)
        }
        // The legacy workflow command validates its own scope.
        Command::CheckReviewWorkflow(args) => run_review_workflow(&args),
        // Listing rules does not run checks.
        Command::Rules(args) => list_rules(args),
        // Explicit approval is the only dispatch that renews a lock record.
        Command::Exempt(args) => run_exemption(args),
        // Keep the original Rust types command aligned with the built-in rule.
        Command::CheckRustTypes { files, format } => {
            // Run the same native probe as the unified check.
            run_check(files, None, format, false, false, RUST_TYPES, None, None)
        }
        // Loop checks share source discovery with other AST reviews.
        Command::CheckLoopUsage { files, format } => {
            // Select loop-specific findings before rendering.
            SourceCommand::Review(boring_linter::general::SourceReview::Loops)
                .run(&selected(&files)?, format)
        }
        // Use both language visitors for anonymous payloads.
        Command::CheckTuples { files, format } => {
            // Restrict the shared review to tuple syntax.
            SourceCommand::Review(boring_linter::general::SourceReview::Tuples)
                .run(&selected(&files)?, format)
        }
        // Literal scanning does not depend on control-flow keywords.
        Command::CheckLiterals { files, format } => {
            // Let each language classify its own named constants.
            SourceCommand::Literals.run(&selected(&files)?, format)
        }
        // Retain the caller's Rust threshold.
        Command::CheckRustStrings(args) => {
            // Pattern counts come from the Rust syntax tree.
            SourceCommand::RustStrings(args.min_values).run(&selected(&args.files)?, args.format)
        }
        // Retain the caller's Python threshold.
        Command::CheckPythonStrings(args) => {
            // Python cases use a different parser from Rust patterns.
            SourceCommand::PythonStrings(args.min_values).run(&selected(&args.files)?, args.format)
        }
        // Select Rust return declarations independently of tuple expressions.
        Command::CheckRustResults { files, format } => {
            // Only inspect explicitly declared results.
            SourceCommand::RustResults.run(&selected(&files)?, format)
        }
        // Python result checking has a narrower signature scope.
        Command::CheckPythonResults { files, format } => {
            // Review Python annotations at module level.
            SourceCommand::PythonResults.run(&selected(&files)?, format)
        }
        // Nesting uses the selected per-language limits.
        Command::CheckNesting(args) => run_nesting(&selected(&args.files)?, &args),
        // Engineering scripts have their own discovery policy.
        Command::CheckPythonScripts(args) => run_python_scripts(args),
        // Use the Ruff executable from the selected environment.
        Command::CheckPythonTypes {
            files,
            format,
            ruff,
        } => run_python_types(&selected(&files)?, format, &ruff),
        // Resolve owner modules against the selected files.
        Command::CheckRustLayout { files, format } => run_rust_layout(&selected(&files)?, format),
        // SQLx query paths are interpreted relative to the repository.
        Command::CheckSqlxQueries(args) => {
            // Pass the root before resolving crate-specific paths.
            run_sqlx_queries(boring_linter::git_worktree::Worktree::root()?, &args)
        }
        // Single-domain mode needs only the requested manifest.
        Command::CheckRustSingleDomain { manifest, format } => {
            // Avoid discovering unrelated workspace members.
            run_single_domain_layout(&manifest, format)
        }
        // Build independent language policies from the same CLI boundary list.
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
            // A disabled keyword signal must ignore the default keyword list too.
            let keywords_enabled = boundaries.contains(&Boundary::Keyword);
            let rust = IntentBoundaries {
                blank_line: boundaries.contains(&Boundary::BlankLine),
                brace: boundaries.contains(&Boundary::Brace),
                indentation: boundaries.contains(&Boundary::Indentation),
                // Honor the Rust keyword list only for enabled signals.
                keywords: if keywords_enabled {
                    // Transfer the user's Rust keywords without copying.
                    rust_keywords
                } else {
                    // Use the empty default to suppress Rust keywords.
                    Default::default()
                },
                brace_depth,
                indent_depth,
                indent_width,
            };
            let python = IntentBoundaries {
                brace: false,
                // Python has its own declaration vocabulary.
                keywords: if keywords_enabled {
                    // Move Python keywords independently of Rust defaults.
                    python_keywords
                } else {
                    // Use the empty default to suppress Python keywords.
                    Default::default()
                },
                ..rust.clone()
            };
            run_intent_comments(&selected(&files)?, format, &rust, &python)
        }
        // Forward snapshot and rule selection together to the unified check.
        Command::Check {
            files,
            staged,
            patch_only,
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
            patch_only,
            &rules,
            max_shell_percent,
            migration_base.as_deref(),
        ),
    }
}

// boring:reason[94] Clap reads process arguments and can terminate the process. tests/check.rs invokes the binary for all three exit codes.
// boring:reason[95] Process arguments cannot be varied inside a test thread. Generated command cases exercise run and the keyword parser independently.
fn main() -> ExitCode {
    // Reserve a distinct exit status for execution failures.
    match run(Cli::parse().command) {
        // Clean checks succeed and actionable findings return one.
        Ok(findings) => ExitCode::from(u8::from(findings)),
        // Report operational failures on stderr to preserve JSON stdout.
        Err(err) => {
            // Include the underlying parser or filesystem explanation.
            eprintln!("error: {err}");
            ExitCode::from(EXECUTION_FAILURE)
        }
    }
}

#[cfg(test)]
mod tests_for_parse_comment_keyword;

#[cfg(test)]
mod tests_for_human_path;

#[cfg(test)]
mod tests_for_human_text;

#[cfg(test)]
mod tests_for_render;

#[cfg(test)]
mod tests_for_render_with_rules;

#[cfg(test)]
mod tests_for_validate_file;

#[cfg(test)]
mod tests_for_run;
