//! theme: intent_comments_cli
//! Use the same file selection and output policy for both languages while preserving their boundary settings.

use crate::source_selection;
use std::io;

use boring_linter::general::IntentBoundaries;
use boring_linter::git_worktree::Worktree;
use boring_linter::rust::check_intent_comments;

use crate::Format;
const PYTHON: &str = "py";

pub(crate) fn run_intent_comments(
    tree: &Worktree,
    // boring:reason[50] Format is a Copy enum passed to the shared renderer.
    format: Format,
    rust_boundaries: &IntentBoundaries,
    python_boundaries: &IntentBoundaries,
) -> io::Result<bool> {
    let python_enabled = python_boundaries.blank_line
        || python_boundaries.indentation
        || !python_boundaries.keywords.is_empty();
    let python = |path: &std::path::Path| path.extension().is_some_and(|ext| ext == PYTHON);
    source_selection::run(
        tree,
        format,
        |path| python_enabled || !python(path),
        |path, source| {
            // Python does not interpret braces as block delimiters.
            if python(path) {
                // Pass only the selected Python boundaries to its parser.
                boring_linter::python::check_intent_comments(path, source, python_boundaries)
                    .map_err(io::Error::other)
            // Remaining sources are Rust because SQL was filtered before reading.
            } else {
                // Preserve Rust keyword and brace settings separately.
                check_intent_comments(path, source, rust_boundaries).map_err(io::Error::other)
            }
        },
    )
}

pub(crate) fn default_boundaries(rust: bool) -> IntentBoundaries {
    const RUST_KEYWORDS: &[&str] = &["struct", "enum", "trait"];
    const PYTHON_KEYWORDS: &[&str] = &["class"];
    const DEPTH: usize = 2;
    const WIDTH: usize = 4;
    // Declaration keywords follow each language's grammar.
    let keywords = if rust {
        // Rust types and traits introduce documented blocks.
        RUST_KEYWORDS
    // Python type declarations use class regardless of their bases.
    } else {
        // Function signatures have their own annotation checks.
        PYTHON_KEYWORDS
    };
    IntentBoundaries {
        blank_line: true,
        brace: rust,
        indentation: true,
        // boring:reason[24] Callers customize this owned list of at most three defaults without changing other scans.
        keywords: keywords.iter().map(|word| (*word).into()).collect(),
        brace_depth: DEPTH.try_into().unwrap(),
        indent_depth: DEPTH.try_into().unwrap(),
        indent_width: WIDTH.try_into().unwrap(),
    }
}

#[cfg(test)]
mod tests_for_default_boundaries;

#[cfg(test)]
mod tests_for_run_intent_comments;
