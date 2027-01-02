//! theme: source_scan
//! Select applicable source visitors and combine their results with the SQL analysis of the same files.

use std::io;
use std::path::Path;

use boring_linter::rust;

use crate::human_path;
use crate::rules::{Rule, SourceLanguage};

const PYTHON: &str = "py";
const RUST: &str = "rs";
const SQL_STACK: usize = 16 * 1024 * 1024;
const SQL_PANIC: &str = "SQL worker panicked";
const SOURCE_PANIC: &str = "source check worker panicked";
// Limit simultaneous syntax trees on machines reporting many logical CPUs.
const MAX_WORKERS: usize = 8;
const FIRST_WORKER: usize = 0;
const SERIAL: usize = 1;

fn enabled(rule: &Rule, selected: &[u16]) -> bool {
    rule.source_check.is_some_and(|check| {
        // Explicit selection overrides the default flag.
        if selected.is_empty() {
            // Use the catalog default for an unfiltered check.
            check.by_default
        } else {
            // An explicit list is exhaustive.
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
        .any(|path| path.extension().is_some_and(|ext| ext == PYTHON));
    let has_rust = paths
        .iter()
        .any(|path| path.extension().is_some_and(|ext| ext == RUST));
    let has_owner = paths.iter().any(|path| rust::is_type_owner(path));
    // boring:reason[24] The summary needs the complete ordered subset of catalog entries for merging with project checks.
    crate::rules::RULES
        .iter()
        .filter(|rule| {
            // Database analysis knows whether its prerequisites were present.
            if let Some(applicable) = database.applicable(rule.number) {
                // Selection cannot manufacture evidence absent from this snapshot.
                return applicable && (selected.is_empty() || selected.contains(&rule.number));
            }
            // Project-only checks are reported by their own runners.
            if !enabled(rule, selected) {
                // No enabled syntax visitor owns this rule.
                return false;
            }
            // Report a check only for a language present in this snapshot.
            match rule.source_check.unwrap().applicability {
                // Rust-only visitors require an rs file.
                SourceLanguage::Rust => has_rust,
                // Python-only visitors require a py file.
                SourceLanguage::Python => has_python,
                // Either language suffices for a shared rule.
                SourceLanguage::Both => has_rust || has_python,
                // Owner checks require a matching module filename.
                SourceLanguage::Owner => has_owner,
            }
        })
        .map(|rule| rule.number)
        .collect()
}

// Workers borrow these ordered plans to preserve catalog order for ties.
#[derive(Default)]
struct Visitors {
    // boring:reason[24] All Rust files reuse this bounded slice of catalog callbacks.
    rust: Vec<crate::rules::Scan>,
    // boring:reason[24] Keep Python callbacks separate to avoid decoding files without applicable rules.
    python: Vec<crate::rules::Scan>,
}

pub(crate) fn scan_sources<'a>(
    paths: &[&'a Path],
    selected: &[u16],
    // boring:reason[50] A Copy path reference marks whether the snapshot covers the full worktree.
    full_root: Option<&Path>,
    // boring:reason[50] The Copy callback shares package evidence across worker selection and SQL analysis.
    manifest: impl Fn(&Path) -> io::Result<bool> + Sync,
    // boring:reason[50] The scope owns this reader while its workers borrow it concurrently.
    read: impl Fn(usize) -> io::Result<String> + Sync,
) -> io::Result<crate::database::ScanReport<'a>> {
    // Build each language plan once. Files share function pointers but never source buffers.
    let checks = {
        // boring:reason[24] Deduplicate groups before launching workers so sibling rules share a visitor.
        let mut groups = std::collections::BTreeSet::new();
        // Each catalog group contributes at most one visitor per language.
        let mut plan = Visitors::default();
        // Choose a group if at least one of its rules is requested.
        for check in crate::rules::RULES
            .iter()
            .filter(|rule| enabled(rule, selected))
            .filter_map(|rule| rule.source_check)
            .filter(|check| groups.insert(check.group))
        {
            // Missing language callbacks contribute nothing.
            plan.rust.extend(check.rust);
            plan.python.extend(check.python);
        }
        plan
        // boring:reason[51] Freeze both visitor lists immediately after the last group has registered.
    };
    let mut report = std::thread::scope(|scope| {
        // Cross-file SQL analysis keeps its own ordered pass and larger parser stack.
        let sql_worker =
            // Avoid starting a SQL parser for a syntax-only selection.
            if selected.is_empty() || selected.iter().any(|n| crate::database::RULES.contains(n)) {
                // Spawn only for checks that consult database evidence.
                Some(
                    std::thread::Builder::new()
                        .stack_size(SQL_STACK)
                        .spawn_scoped(scope, || {
                            // Preserve the same reader and repository boundary as the syntax workers.
                            crate::database::scan_snapshot(paths, selected, full_root, &manifest, &read)
                        })?,
                )
            } else {
                // A syntax-only run must not open unrelated SQL files.
                None
            };
        let count = std::thread::available_parallelism()
            .map_or(SERIAL, usize::from)
            .min(MAX_WORKERS)
            .min(paths.len());
        // boring:reason[24] Launch the bounded worker set before joining so independent files parse concurrently.
        let workers: Vec<_> = (FIRST_WORKER..count)
            .take_while(|_| !checks.rust.is_empty() || !checks.python.is_empty())
            .map(|offset| {
                // Borrow the shared plan, moving only this worker's starting index.
                let checks = &checks;
                let read = &read;
                scope.spawn(move || -> io::Result<_> {
                    // boring:reason[24] Keep each partition private until all its paths parse successfully.
                    let mut findings = Vec::new();
                    // Stride through the original positions so staged blob lookup never loses its index.
                    for position in (offset..paths.len()).step_by(count) {
                        // Select the visitors before opening a path with no relevant checks.
                        let path = paths[position];
                        // boring:reason[25] Never feed SQL or an unrecognized extension to the Rust parser.
                        let visitors = match path.extension().and_then(|ext| ext.to_str()) {
                            // Python checks can share a decoded source buffer.
                            Some(PYTHON) => &checks.python,
                            // Rust uses its own visitor list.
                            Some(RUST) => &checks.rust,
                            // The SQL worker handles standalone SQL.
                            _ => continue,
                        };
                        let error = |error: io::Error| {
                            // Include the escaped repository path in parser and read errors.
                            io::Error::other(format!("{}: {error}", human_path(path)))
                        };
                        // boring:reason[25] Unselected languages must not incur reads or decoding failures.
                        if visitors.is_empty() {
                            // No visitor in this partition can use this path.
                            continue;
                        }
                        let text = read(position).map_err(error)?;
                        // Share a single decoded buffer until all applicable scans complete.
                        for scan in visitors {
                            // A parse failure from any group invalidates the snapshot.
                            findings.extend(scan(path, &text).map_err(error)?);
                        }
                    }
                    // Visitors shared by sibling rules may emit unrequested diagnostics.
                    if !selected.is_empty() {
                        // Filter before handing the partition to the coordinator.
                        findings.retain(|item| {
                            // Only named rules in the request may affect its outcome.
                            crate::rules::by_code(item.rule)
                                .is_some_and(|rule| selected.contains(&rule.number))
                        });
                    }
                    Ok(findings)
                    // boring:reason[51] The selected-rule filter needs the complete partition before transfer.
                })
            })
            .collect();
        // Database evidence stays paired with the same worker's findings.
        let mut merged = match sql_worker {
            // Propagate parse and join failures without emitting a partial report.
            Some(worker) => worker.join().map_err(|_| io::Error::other(SQL_PANIC))??,
            // No database pass means no SQL applicability evidence.
            None => Default::default(),
        };
        // Joining in partition order makes worker failures reproducible for a fixed worker count.
        for worker in workers {
            // A worker panic must block the gate even when other partitions passed.
            merged.diagnostics.extend(
                worker
                    .join()
                    .map_err(|_| io::Error::other(SOURCE_PANIC))??,
            );
        }
        Ok::<_, io::Error>(merged)
        // boring:reason[51] Only the last successful join completes the report.
    })?;
    report.diagnostics.sort_by(|a, b| {
        // Preserve path, position and rule ordering independently of scheduling.
        a.path
            .cmp(b.path)
            .then_with(|| a.line.cmp(&b.line))
            .then_with(|| a.rule.cmp(b.rule))
    });
    Ok(report)
    // boring:reason[51] Sorting requires all joined diagnostics and immediately precedes return.
}

#[cfg(test)]
mod tests_for_scan_sources;

#[cfg(test)]
mod tests_for_applicable_rules;
#[cfg(test)]
mod tests_for_enabled;
