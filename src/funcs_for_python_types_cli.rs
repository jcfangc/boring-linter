use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use boring_linter::git_worktree::Worktree;
use boring_linter::python::check_type_ignores;

use boring_linter::{Diagnostic, Severity};

use crate::funcs_for_ruff::run_ruff;
use crate::{Format, human_path, render, validate_file};

pub(crate) fn run_python_types(
    files: &[PathBuf],
    format: Format,
    ruff: Option<&Path>,
) -> io::Result<bool> {
    let worktree = Worktree::discover((!files.is_empty()).then_some(files))?;
    let mut findings = Vec::new();
    let paths: Vec<_> = worktree
        .sources
        .iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "py"))
        .collect();
    for path in &paths {
        let full_path = worktree.root.join(path);
        let checked = (|| {
            validate_file(&full_path)?;
            let source = fs::read_to_string(full_path)?;
            check_type_ignores(path, &source)
                .map_err(|error| io::Error::other(format!("{error:?}")))
        })();
        findings.extend(
            checked.map_err(|error| io::Error::other(format!("{}: {error}", human_path(path))))?,
        );
    }
    let any_findings = if let Some(ruff) = ruff.filter(|_| !paths.is_empty()) {
        let files: Vec<_> = paths.iter().map(|path| worktree.root.join(path)).collect();
        run_ruff(
            ruff,
            &files,
            &["check", "--isolated", "--ignore-noqa", "--select", "ANN401"],
        )?
    } else {
        Vec::new()
    };
    findings.extend(any_findings.iter().map(|item| {
        Diagnostic {
            rule: "PYTHON_ANY_TYPE",
            path: item
                .filename
                .strip_prefix(&worktree.root)
                .unwrap_or(&item.filename),
            line: item.location.row.get(),
            severity: Severity::Review,
            cause: format!("Ruff {}: {}", item.code, item.message),
            remedy: "Use a concrete type or validate and narrow the input at the data boundary.",
            exemption_reason: None,
        }
    }));
    findings.sort_by(|a, b| (a.path, a.line, a.rule).cmp(&(b.path, b.line, b.rule)));
    render(io::stdout().lock(), format, &findings)?;
    Ok(!findings.is_empty())
}
