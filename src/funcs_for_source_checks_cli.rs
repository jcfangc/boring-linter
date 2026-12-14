use crate::funcs_for_review_workflow_cli::render_source;
use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::PathBuf;

use boring_linter::git_worktree::Worktree;
use boring_linter::{Diagnostic, python, rust};
use clap::Args;

use crate::{Format, human_path, validate_file};

pub(crate) fn run_rust_results(files: &[PathBuf], format: Format) -> io::Result<bool> {
    run_source_check(files, format, Some("rs"), |path, source| {
        rust::check_result_tuples(path, source).map_err(io::Error::other)
    })
}

pub(crate) fn run_python_results(files: &[PathBuf], format: Format) -> io::Result<bool> {
    run_source_check(files, format, Some("py"), |path, source| {
        python::check_result_tuples(path, source).map_err(io::Error::other)
    })
}

pub(crate) fn run_rust_types(files: &[PathBuf], format: Format) -> io::Result<bool> {
    run_source_check(files, format, Some("rs"), |path, source| {
        rust::check_any_types(path, source).map_err(io::Error::other)
    })
}

#[derive(Args)]
pub(crate) struct StringMatchArgs {
    files: Vec<PathBuf>,
    /// Minimum number of distinct literal patterns in one match.
    #[arg(long, default_value = "3")]
    min_values: NonZeroUsize,
    #[arg(long, value_enum, default_value = "human")]
    format: Format,
}

pub(crate) fn run_rust_strings(args: StringMatchArgs) -> io::Result<bool> {
    run_source_check(&args.files, args.format, Some("rs"), |path, source| {
        rust::review_string_matches(path, source, args.min_values.get()).map_err(io::Error::other)
    })
}

pub(crate) fn run_python_strings(args: StringMatchArgs) -> io::Result<bool> {
    run_source_check(&args.files, args.format, Some("py"), |path, source| {
        python::review_string_matches(path, source, args.min_values.get()).map_err(io::Error::other)
    })
}

pub(crate) fn run_literals(files: &[PathBuf], format: Format) -> io::Result<bool> {
    run_source_check(files, format, None, |path, source| {
        if path.extension().is_some_and(|ext| ext == "py") {
            python::review_literals(path, source).map_err(io::Error::other)
        } else {
            rust::review_literals(path, source).map_err(io::Error::other)
        }
    })
}

pub(crate) fn run_source_review(
    files: &[PathBuf],
    format: Format,
    mode: boring_linter::general::SourceReview,
) -> io::Result<bool> {
    run_source_check(files, format, None, |path, source| {
        if path.extension().is_some_and(|ext| ext == "py") {
            python::review_source(path, source, mode).map_err(io::Error::other)
        } else {
            rust::review_source(path, source, mode).map_err(io::Error::other)
        }
    })
}

fn run_source_check(
    files: &[PathBuf],
    format: Format,
    extension: Option<&str>,
    check: impl for<'a> Fn(&'a std::path::Path, &str) -> io::Result<Vec<Diagnostic<'a>>>,
) -> io::Result<bool> {
    let worktree = Worktree::discover((!files.is_empty()).then_some(files))?;
    let mut findings = Vec::new();
    for path in worktree.sources.iter().filter(|path| {
        extension.is_none_or(|wanted| path.extension().is_some_and(|ext| ext == wanted))
    }) {
        let full_path = worktree.root.join(path);
        let checked = (|| {
            validate_file(&full_path)?;
            let source = fs::read_to_string(full_path)?;
            check(path, &source)
        })();
        findings.extend(
            checked.map_err(|error| io::Error::other(format!("{}: {error}", human_path(path))))?,
        );
    }
    render_source(format, findings, &worktree.root, Some(&worktree.root))
}
