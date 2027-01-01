//! theme: check_scripts
//! Select tracked Python entry points and compare CI and pre-commit coverage.
use crate::funcs_for_script_probes::probe_script_policy;
use crate::funcs_for_script_reuse::{Calls, script_calls};
use boring_linter::consts::{RUFF_PROBES, SINGLE_ENTRY};
use boring_linter::{Diagnostic, Severity, python};
use std::{fs, io, path::Path};

const ANNOTATIONS: u16 = 31;
const CI_ONLY: u16 = 32;
const HOOK_ONLY: u16 = 33;
const FIRST_PROBE: u16 = 34;
const LAST_PROBE: u16 = 43;
const PYTHON: &str = "py";
const SCRIPTS: &str = "scripts";
const ONE_CALL: usize = 1;
const FILE_START: usize = 1;
const CI_REASON: &str = "Found a call in CI. No resolvable call found in pre-commit.";
const HOOK_REASON: &str = "Found a call in pre-commit. No resolvable call found in CI.";

// A directional difference borrows both sets to avoid copying repository paths.
struct Direction<'a> {
    number: u16,
    primary: &'a std::collections::BTreeSet<std::path::PathBuf>,
    other: &'a std::collections::BTreeSet<std::path::PathBuf>,
    cause: &'static str,
}

pub(crate) fn discover(
    root: &Path,
    restrict: bool,
    rules: &[u16],
    config: &boring_linter::Config,
) -> io::Result<Option<Calls>> {
    // Explicit file selection supplies the script list without scanning workflows.
    let discover_scripts = !restrict
        && (rules.is_empty()
            || rules
                .iter()
                .any(|rule| matches!(*rule, ANNOTATIONS | FIRST_PROBE..=LAST_PROBE)));
    // Either reuse rule needs both sets even when run alone.
    if discover_scripts
        || rules.contains(&CI_ONLY)
        || rules.contains(&HOOK_ONLY)
        || rules.contains(&SINGLE_ENTRY)
    {
        // Propagate malformed workflows to the caller.
        return script_calls(
            root,
            config,
            rules.is_empty() || rules.contains(&SINGLE_ENTRY),
        )
        .map(Some);
    }
    Ok(None)
}
pub(crate) fn check<'a>(
    root: &Path,
    paths: &[&'a Path],
    restrict: bool,
    rules: &[u16],
    // boring:reason[50] Option of a borrowed set pair is Copy and preserves absence.
    reuse: Option<&'a Calls>,
    numbers: &mut Vec<u16>,
    diagnostics: &mut Vec<Diagnostic<'a>>,
) -> io::Result<()> {
    // Restrict directional reporting to runs that requested discovery.
    if let Some(Calls { ci, hook, tasks }) = reuse {
        // Count occurrences independently of the sets used for rules 32 and 33.
        if rules.contains(&SINGLE_ENTRY) || rules.is_empty() && !tasks.is_empty() {
            // A single task can span many steps and repeated calls to the same path.
            numbers.push(SINGLE_ENTRY);
            let rule = crate::rules::by_number(SINGLE_ENTRY).unwrap();
            diagnostics.extend(
                tasks
                    .iter()
                    .filter(|task| task.count > ONE_CALL)
                    .map(|task| Diagnostic {
                        rule: rule.code,
                        path: &task.path,
                        line: FILE_START,
                        severity: Severity::Review,
                        cause: format!(
                            "{} invokes tracked project scripts {} times.",
                            task.name, task.count
                        ),
                        remedy: rule.requirements,
                        exemption_reason: None,
                    }),
            );
        }
        // Each side owns a distinct rule and can be reviewed independently.
        for Direction {
            number,
            primary,
            other,
            cause,
        } in [
            Direction {
                number: CI_ONLY,
                primary: ci,
                other: hook,
                cause: CI_REASON,
            },
            Direction {
                number: HOOK_ONLY,
                primary: hook,
                other: ci,
                cause: HOOK_REASON,
            },
        ] {
            // boring:reason[25] Explicit selection can request one direction even for an empty project.
            if rules.contains(&number) || rules.is_empty() && !(ci.is_empty() && hook.is_empty()) {
                // Record execution even when every script is shared.
                numbers.push(number);
                let rule = crate::rules::by_number(number).unwrap();
                diagnostics.extend(primary.difference(other).map(|path| Diagnostic {
                    rule: rule.code,
                    path,
                    line: FILE_START,
                    severity: Severity::Review,
                    cause: cause.into(),
                    remedy: rule.requirements,
                    exemption_reason: None,
                }));
            }
        }
    }
    let explicitly_selected_scripts = restrict
        && rules
            .iter()
            .any(|rule| matches!(*rule, ANNOTATIONS | FIRST_PROBE..=LAST_PROBE));
    // boring:reason[24] Retain one reference per selected script for annotation and Ruff passes.
    let scripts: Vec<_> = paths
        .iter()
        .copied()
        .filter(|path| {
            // Explicit selection admits scripts outside the conventional directory.
            path.extension().is_some_and(|ext| ext == PYTHON)
                && (explicitly_selected_scripts
                    || path.starts_with(SCRIPTS)
                    || reuse.as_ref().is_some_and(|Calls { ci, hook, .. }| {
                        // Either caller establishes an engineering entry point.
                        ci.contains(*path) || hook.contains(*path)
                    }))
        })
        .collect();
    // An explicit annotation check is still a completed check for an empty list.
    if rules.contains(&ANNOTATIONS) || rules.is_empty() && !scripts.is_empty() {
        // Record the rule once for the entire batch.
        numbers.push(ANNOTATIONS);
        // Report parser errors with the path of the failing script.
        for path in &scripts {
            // Decode each selected source once for the AST visitor.
            let source = fs::read_to_string(root.join(path))?;
            diagnostics.extend(
                python::review_variable_annotations(path, &source)
                    .map_err(|error| io::Error::other(format!("{path:?}: {error}")))?,
            );
        }
    }
    // boring:reason[24] Share the bounded rule selection across all per-file Ruff invocations.
    let probes: Vec<_> = RUFF_PROBES
        .iter()
        .map(|probe| probe.number)
        .filter(|number| rules.contains(number) || rules.is_empty() && !scripts.is_empty())
        .collect();
    // Skip process startup when only structural checks were selected.
    if !probes.is_empty() {
        // Ruff configuration may differ across directories.
        for path in scripts {
            // Keep each finding attached to its own source path.
            diagnostics.extend(probe_script_policy(root, path, &probes)?);
        }
        numbers.extend(probes);
    }
    Ok(())
}

#[cfg(test)]
mod tests_for_check;
#[cfg(test)]
mod tests_for_discover;
