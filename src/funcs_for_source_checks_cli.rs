//! theme: source_checks_cli
//! Route explicit language checks through the common Git snapshot and renderer.
use crate::{Format, source_selection};
use boring_linter::{Diagnostic, general::SourceReview, git_worktree::Worktree, python, rust};
use clap::Args;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

pub(crate) const DEFAULT_MIN_VALUES: usize = 3;
const PYTHON: &str = "py";
const RUST: &str = "rs";

// Keep the minimum distinct pattern count independent of the selected language.
#[derive(Args)]
pub(crate) struct StringMatchArgs {
    pub(crate) files: Vec<PathBuf>,
    /// Minimum number of distinct literal patterns in one match.
    #[arg(long, default_value_t = NonZeroUsize::new(DEFAULT_MIN_VALUES).unwrap())]
    pub(crate) min_values: NonZeroUsize,
    #[arg(long, value_enum, default_value = "human")]
    pub(crate) format: Format,
}

// The requested command determines both the file filter and its source visitor.
pub(crate) enum SourceCommand {
    RustResults,
    PythonResults,
    RustStrings(NonZeroUsize),
    PythonStrings(NonZeroUsize),
    Literals,
    Review(SourceReview),
}

impl SourceCommand {
    pub(crate) fn run(
        &self,
        tree: &Worktree,
        // boring:reason[50] Format is a Copy enum forwarded to the renderer.
        format: Format,
    ) -> io::Result<bool> {
        // Language-specific commands reject unrelated files before opening them.
        let extension = match self {
            // Rust result and string checks require Rust syntax.
            Self::RustResults | Self::RustStrings(_) => Some(RUST),
            // Python result and string checks require Python syntax.
            Self::PythonResults | Self::PythonStrings(_) => Some(PYTHON),
            // The shared traversal already excludes SQL.
            Self::Literals | Self::Review(_) => None,
        };
        source_selection::run(
            tree,
            format,
            |path| extension.is_none_or(|wanted| path.extension().is_some_and(|ext| ext == wanted)),
            |path, source| self.inspect(path, source),
        )
    }

    fn inspect<'a>(&self, path: &'a Path, source: &str) -> io::Result<Vec<Diagnostic<'a>>> {
        // The extension determines the parser even for checks shared by both languages.
        if path.extension().is_some_and(|ext| ext == PYTHON) {
            // Python visitors share the same parser error type.
            let result = match self {
                // Inspect annotated returns at the Python declaration site.
                Self::PythonResults => python::check_result_tuples(path, source),
                // Count distinct unguarded patterns with the caller's threshold.
                Self::PythonStrings(min) => python::review_string_matches(path, source, min.get()),
                // Respect Python constant declarations.
                Self::Literals => python::review_literals(path, source),
                // Select loop or tuple review independently.
                Self::Review(mode) => python::review_source(path, source, *mode),
                // Rust-only modes have no evidence in a Python file.
                Self::RustResults | Self::RustStrings(_) => return Ok(Default::default()),
            };
            return result.map_err(io::Error::other);
        }
        // SQL is excluded before the visitor runs, leaving only Rust sources.
        let result = match self {
            // Inspect return types in Rust function signatures.
            Self::RustResults => rust::check_result_tuples(path, source),
            // Apply the requested limit to each match independently.
            Self::RustStrings(min) => rust::review_string_matches(path, source, min.get()),
            // Respect Rust constant and enum declarations.
            Self::Literals => rust::review_literals(path, source),
            // Preserve the selected review mode on the Rust visitor.
            Self::Review(mode) => rust::review_source(path, source, *mode),
            // Python-only modes cannot report Rust findings.
            Self::PythonResults | Self::PythonStrings(_) => return Ok(Default::default()),
        };
        result.map_err(io::Error::other)
    }
}

#[cfg(test)]
mod tests_for_inspect;

#[cfg(test)]
mod tests_for_run;
