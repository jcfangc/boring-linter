use std::io;
use std::path::Path;

use boring_linter::{Diagnostic, rust};

use crate::human_path;
use crate::rules::{Rule, SourceLanguage};

fn enabled(rule: &Rule, selected: &[u16]) -> bool {
    rule.source_check.is_some_and(|check| {
        if selected.is_empty() {
            check.by_default
        } else {
            selected.contains(&rule.number)
        }
    })
}

pub(crate) fn applicable_rules(
    paths: &[&Path],
    selected: &[u16],
    database: &crate::database::DatabaseSources,
) -> Vec<u16> {
    let has_python = paths
        .iter()
        .any(|path| path.extension().is_some_and(|ext| ext == "py"));
    let has_rust = paths
        .iter()
        .any(|path| path.extension().is_some_and(|ext| ext == "rs"));
    let has_owner = paths.iter().any(|path| rust::is_type_owner(path));
    crate::rules::RULES
        .iter()
        .filter(|rule| {
            if let Some(applicable) = database.applicable(rule.number) {
                return applicable && (selected.is_empty() || selected.contains(&rule.number));
            }
            if !enabled(rule, selected) {
                return false;
            }
            match rule.source_check.unwrap().applicability {
                SourceLanguage::Rust => has_rust,
                SourceLanguage::Python => has_python,
                SourceLanguage::Both => has_rust || has_python,
                SourceLanguage::Owner => has_owner,
            }
        })
        .map(|rule| rule.number)
        .collect()
}

pub(crate) fn scan_sources<'a>(
    paths: &[&'a Path],
    selected: &[u16],
    full_root: Option<&Path>,
    read: impl Fn(usize) -> io::Result<String> + Sync,
) -> io::Result<(Vec<Diagnostic<'a>>, crate::database::DatabaseSources)> {
    let mut diagnostics = Vec::new();
    let database = std::thread::scope(|scope| {
        let sql_worker =
            if selected.is_empty() || selected.iter().any(|n| crate::database::RULES.contains(n)) {
                // SQL expressions can refer to a definition seen in an earlier file.
                Some(
                    std::thread::Builder::new()
                        .stack_size(16 * 1024 * 1024)
                        .spawn_scoped(scope, || {
                            crate::database::scan(paths, selected, full_root, &read)
                        })?,
                )
            } else {
                None
            };
        let mut workers = Vec::new();
        let mut groups = std::collections::BTreeSet::new();
        for check in crate::rules::RULES
            .iter()
            .filter(|rule| enabled(rule, selected))
            .filter_map(|rule| rule.source_check)
            .filter(|check| groups.insert(check.group))
        {
            let read = &read;
            workers.push(scope.spawn(move || -> io::Result<_> {
                let mut findings = Vec::new();
                for (position, &path) in paths.iter().enumerate() {
                    if boring_linter::git_worktree::is_sql(path) {
                        continue;
                    }
                    let scan = if path.extension().is_some_and(|ext| ext == "py") {
                        check.python
                    } else {
                        check.rust
                    };
                    if let Some(scan) = scan {
                        let result = read(position).and_then(|source| scan(path, &source));
                        findings.extend(result.map_err(|error| {
                            io::Error::other(format!("{}: {error}", human_path(path)))
                        })?);
                    }
                }
                if !selected.is_empty() {
                    findings.retain(|item| {
                        crate::rules::by_code(item.rule)
                            .is_some_and(|rule| selected.contains(&rule.number))
                    });
                }
                Ok(findings)
            }));
        }
        for worker in workers {
            diagnostics.extend(
                worker
                    .join()
                    .map_err(|_| io::Error::other("source check worker panicked"))??,
            );
        }
        let Some(worker) = sql_worker else {
            return Ok::<_, io::Error>(crate::database::DatabaseSources::default());
        };
        let (sql_findings, sources) = worker
            .join()
            .map_err(|_| io::Error::other("SQL worker panicked"))??;
        diagnostics.extend(sql_findings);
        Ok(sources)
    })?;
    diagnostics.sort_by(|a, b| (a.path, a.line, a.rule).cmp(&(b.path, b.line, b.rule)));
    Ok((diagnostics, database))
}
