use crate::funcs_for_review_workflow_cli::render_source;
use std::fs;
use std::io;
use std::path::PathBuf;

use boring_linter::general::IntentBoundaries;
use boring_linter::git_worktree::Worktree;
use boring_linter::rust::check_intent_comments;

use crate::{Format, human_path, validate_file};

pub(crate) fn run_intent_comments(
    files: &[PathBuf],
    format: Format,
    rust_boundaries: &IntentBoundaries,
    python_boundaries: &IntentBoundaries,
) -> io::Result<bool> {
    let worktree = Worktree::discover((!files.is_empty()).then_some(files))?;
    let mut findings = Vec::new();
    for path in worktree
        .sources
        .iter()
        .filter(|path| !boring_linter::git_worktree::is_sql(path))
    {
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
    render_source(format, findings, &worktree.root, Some(&worktree.root))
}

pub(crate) fn default_boundaries(rust: bool) -> IntentBoundaries {
    IntentBoundaries {
        blank_line: true,
        brace: rust,
        indentation: true,
        keywords: if rust {
            &["struct", "enum", "trait"][..]
        } else {
            &["class"][..]
        }
        .iter()
        .map(|word| (*word).into())
        .collect(),
        brace_depth: 2.try_into().unwrap(),
        indent_depth: 2.try_into().unwrap(),
        indent_width: 4.try_into().unwrap(),
    }
}
